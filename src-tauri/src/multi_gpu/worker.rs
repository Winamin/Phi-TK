use super::{
    protocol::{codec_extension, emit, segment_path, Event, Request, Segment, WorkerInit},
    PROGRESS_INTERVAL,
};
use crate::{
    render::{encoder_qp, YuvTarget},
    vulkan_encode::VulkanVideoCodec,
    vulkan_video::VideoContext,
};
use anyhow::{ensure, Context, Result};
use macroquad::{prelude::*, window::miniquad_context};
use prpr::{
    core::{render_devices, MSRenderTarget},
    fs,
    scene::{GameMode, LoadingScene},
    time::TimeManager,
    ui::{FontArc, TextPainter},
    Main,
};
use std::{
    cell::{Cell, RefCell},
    fs::File,
    io::{BufRead, Write},
    rc::Rc,
    time::{Duration, Instant},
};

mod encoder;
use encoder::EncoderPipeline;

const SOURCE_IMAGES: usize = 16;
const PRIME_SECONDS: f64 = 2.0;
/// Offscreen frame ring is `MAX_FRAMES_IN_FLIGHT` (2): each GPU target and
/// YUV target is double-buffered to match it.
const RING_FRAMES: usize = 2;

/// Effective GOP length in frames for worker segments. `prepare()` fills in
/// the configured interval; 0 (old `WorkerInit` payloads or a field default)
/// keeps the historical `fps * 2` behavior, and the result is never 0 so the
/// segment-relative `(frame - begin) % interval` stays valid.
fn worker_keyframe_interval(init_frames: u64, fps: u32) -> u64 {
    if init_frames == 0 {
        (fps as u64 * 2).max(1)
    } else {
        init_frames
    }
}

/// Profiling is enabled when Settings turns it on or the legacy
/// `PHITK_WORKER_PROFILE` environment variable is set (OR, never AND). Pure so
/// both sources and their combination are unit-tested.
fn worker_profiling(init_profile: bool, env_present: bool) -> bool {
    init_profile || env_present
}

pub(crate) async fn worker_main() -> Result<()> {
    let result = worker_run().await;
    if let Err(error) = &result {
        emit(Event::Failed(format!("{error:#}")));
    }
    result
}

async fn worker_run() -> Result<()> {
    set_pc_assets_folder(
        &std::env::args()
            .nth(2)
            .context("missing assets directory")?,
    );
    let mut input = std::io::stdin().lock();
    let mut line = String::new();
    input.read_line(&mut line)?;
    let init: WorkerInit = serde_json::from_str(&line)?;
    let mut worker = RenderWorker::new(init).await?;
    loop {
        line.clear();
        if input.read_line(&mut line)? == 0 {
            break;
        }
        match serde_json::from_str(&line)? {
            Request::Render(job) => worker.render(job).await?,
            Request::Stop => break,
        }
    }
    worker.encoder.finish()
}

struct RenderWorker {
    init: WorkerInit,
    targets: Rc<Vec<Rc<MSRenderTarget>>>,
    yuvs: Vec<YuvTarget>,
    mst_slot: Rc<Cell<usize>>,
    encoder: EncoderPipeline,
    painter: TextPainter,
    clock: Rc<RefCell<f64>>,
    scene: Option<Main>,
    next_frame: u64,
    profiling: bool,
}

impl RenderWorker {
    async fn new(init: WorkerInit) -> Result<Self> {
        let actual = render_devices()
            .into_iter()
            .find(|device| device.selected)
            .context("no selected Vulkan renderer device")?;
        ensure!(
            actual.index == init.device.index
                && actual.vendor_id == init.device.vendor_id
                && actual.device_id == init.device.device_id,
            "worker requested #{} {}, but Vulkan selected #{} {}",
            init.device.index,
            init.device.name,
            actual.index,
            actual.name
        );
        let (w, h) = init.dimensions;
        let qp = encoder_qp(&init.params.config, w, h);
        let mut context = if init.params.config.video_codec == "hevc" {
            VideoContext::new_hevc(w, h, qp, SOURCE_IMAGES)
        } else {
            VideoContext::new(w, h, qp, SOURCE_IMAGES)
        }
        .context("Vulkan encoder creation failed")?;
        {
            let vulkan = miniquad_context()
                .vulkan_context()
                .context("missing Vulkan context")?;
            vulkan.enable_offscreen_video();
        }
        let targets: Vec<Rc<MSRenderTarget>> = (0..RING_FRAMES)
            .map(|_| Rc::new(MSRenderTarget::new((w, h), init.params.config.sample_count)))
            .collect();
        let yuvs = (0..RING_FRAMES)
            .map(|_| YuvTarget::new(w, h))
            .collect::<Result<Vec<_>>>()?;
        let mst_slot = Rc::new(Cell::new(0usize));
        if init.run_probe {
            probe_encoder(&init, &targets, &yuvs, &mut context)?;
        }
        let encoder = EncoderPipeline::new(context)?;
        let font = FontArc::try_from_vec(load_file("font.ttf").await?)?;
        let profiling = worker_profiling(
            init.profile,
            std::env::var_os("PHITK_WORKER_PROFILE").is_some(),
        );
        let mut worker = Self {
            init,
            targets: Rc::new(targets),
            yuvs,
            mst_slot,
            encoder,
            painter: TextPainter::new(font),
            clock: Rc::new(RefCell::new(0.0)),
            scene: None,
            next_frame: 0,
            profiling,
        };
        if worker.init.preload_scene {
            worker.reload_scene().await?;
        }
        emit(Event::Ready {
            device: actual.name,
            probed: worker.init.run_probe,
        });
        if worker.scene.is_none() {
            worker.reload_scene().await?;
        }
        Ok(worker)
    }

    async fn reload_scene(&mut self) -> Result<()> {
        // The offscreen pipeline keeps up to two GPU frames in flight; make
        // sure none still references the scene being dropped.
        if let Some(context) = miniquad_context().vulkan_context() {
            context.wait_offscreen_idle();
        }
        drop(self.scene.take());
        self.scene = Some(
            create_scene(
                &self.init,
                &self.clock,
                Rc::clone(&self.targets),
                Rc::clone(&self.mst_slot),
            )
            .await?,
        );
        self.next_frame = 0;
        Ok(())
    }

    async fn render(&mut self, job: Segment) -> Result<()> {
        ensure!(
            job.start < job.end && job.end <= self.init.frames.saturating_sub(self.init.skip),
            "invalid worker frame range"
        );
        let begin = self.init.skip + job.start;
        let end = self.init.skip + job.end;
        let preparation_start = Instant::now();
        if self.next_frame > begin {
            self.reload_scene().await?;
        }
        self.prepare_scene(job, begin)?;
        let preparation = preparation_start.elapsed().as_secs_f64();
        let encode_start = Instant::now();
        let mut heartbeat = Instant::now();
        let mut profile = FrameProfile::new(self.profiling);
        let keyframe_interval = worker_keyframe_interval(
            self.init.keyframe_interval_frames,
            self.init.params.config.fps,
        );
        let fps = self.init.params.config.fps as f64;
        let (width, height) = self.init.dimensions;
        let scene = self.scene.as_mut().context("worker scene missing")?;
        let mut output = self.encoder.segment(
            &segment_path(
                &self.init.directory,
                job,
                &self.init.params.config.video_codec,
            ),
            job.len(),
        )?;

        for frame in begin..end {
            let slot = profile.measure(Stage::Wait, || output.acquire())?;
            let frame_slot = {
                let context = miniquad_context()
                    .vulkan_context()
                    .context("missing Vulkan context")?;
                context.begin_offscreen_frame()
            };
            self.mst_slot.set(frame_slot);
            *self.clock.borrow_mut() = frame as f64 / fps;
            profile.measure(Stage::Update, || {
                if frame != 0 {
                    scene.update()
                } else {
                    Ok(())
                }
            })?;
            profile.measure(Stage::Render, || {
                draw_scene(scene, &mut self.painter, &self.targets[frame_slot])
            })?;
            profile.measure(Stage::Yuv, || {
                self.yuvs[frame_slot].convert(&self.targets[frame_slot].output())
            });
            profile.measure(Stage::Copy, || -> Result<()> {
                copy_to_source(
                    &self.yuvs[frame_slot],
                    output.source_image(slot),
                    output.copy_semaphore(slot),
                    width,
                    height,
                )
            })?;
            output.submit(slot, (frame - begin) % keyframe_interval == 0)?;
            self.next_frame = frame + 1;
            report_progress(&mut heartbeat, job, output.written(), encode_start);
        }
        output.finish()?;
        profile.report(job.len(), encode_start.elapsed());
        emit(Event::Complete {
            job,
            preparation,
            seconds: encode_start.elapsed().as_secs_f64(),
        });
        Ok(())
    }

    /// Advance judgement and animation state from zero. Only the final window
    /// is drawn, avoiding full-resolution rendering of the whole prefix.
    fn prepare_scene(&mut self, job: Segment, begin: u64) -> Result<()> {
        let prime_from = begin
            .saturating_sub((self.init.params.config.fps as f64 * PRIME_SECONDS).ceil() as u64);
        let mut heartbeat = Instant::now();
        let scene = self.scene.as_mut().context("worker scene missing")?;
        while self.next_frame < begin {
            *self.clock.borrow_mut() = self.next_frame as f64 / self.init.params.config.fps as f64;
            if self.next_frame != 0 {
                scene.update()?;
            }
            if self.next_frame >= self.init.skip && self.next_frame >= prime_from {
                let frame_slot = {
                    let context = miniquad_context()
                        .vulkan_context()
                        .context("missing Vulkan context")?;
                    context.begin_offscreen_frame()
                };
                self.mst_slot.set(frame_slot);
                draw_scene(scene, &mut self.painter, &self.targets[frame_slot])?;
                unsafe { get_internal_gl() }.flush();
                let context = miniquad_context()
                    .vulkan_context()
                    .context("missing Vulkan context")?;
                context.finish_offscreen_frame();
            }
            self.next_frame += 1;
            if heartbeat.elapsed() >= PROGRESS_INTERVAL {
                emit(Event::Progress {
                    job,
                    frames: 0,
                    seconds: 0.0,
                });
                heartbeat = Instant::now();
            }
        }
        // Drain pre-roll draws before the encoder timer starts: a rewind's
        // pre-roll belongs to preparation, not to segment render throughput.
        if let Some(context) = miniquad_context().vulkan_context() {
            context.wait_offscreen_idle();
        }
        Ok(())
    }
}

fn draw_scene(scene: &mut Main, painter: &mut TextPainter, target: &MSRenderTarget) -> Result<()> {
    unsafe { get_internal_gl() }
        .quad_gl
        .render_pass(Some(target.input().render_pass));
    scene.render(painter)
}

fn report_progress(heartbeat: &mut Instant, job: Segment, frames: u64, started: Instant) {
    if heartbeat.elapsed() >= PROGRESS_INTERVAL {
        emit(Event::Progress {
            job,
            frames,
            seconds: started.elapsed().as_secs_f64(),
        });
        *heartbeat = Instant::now();
    }
}

/// Copy one frame's Y/UV targets into the NV12 source image and submit the
/// offscreen graphics frame, signalling `signal` when the copy completes.
fn copy_to_source(yuv: &YuvTarget, image: u64, signal: u64, width: u32, height: u32) -> Result<()> {
    let context = miniquad_context()
        .vulkan_context()
        .context("missing Vulkan context")?;
    context.record_yuv_copy_to_image(yuv.y_index, yuv.uv_index, image, signal, width, height);
    context.finish_offscreen_frame();
    Ok(())
}

fn probe_encoder(
    init: &WorkerInit,
    targets: &[Rc<MSRenderTarget>],
    yuvs: &[YuvTarget],
    encoder: &mut VideoContext,
) -> Result<()> {
    let codec = if init.params.config.video_codec == "hevc" {
        VulkanVideoCodec::H265
    } else {
        VulkanVideoCodec::H264
    };
    let probe = init.directory.join(format!(
        "probe-{}.{}",
        std::process::id(),
        codec_extension(&init.params.config.video_codec)
    ));
    let (width, height) = init.dimensions;
    let mut output = File::create(&probe)?;
    let mut free = vec![0usize, 1, 2];
    for frame in 0..crate::vulkan_encode::PROBE_FRAMES {
        if encoder.encoded_in_flight() >= 2 {
            let (_, data, slot) = encoder
                .collect_encoded()
                .context("Vulkan probe collect failed")?;
            output.write_all(&data)?;
            free.push(slot);
        }
        let slot = free.pop().context("no free probe image")?;
        let frame_slot = {
            let context = miniquad_context()
                .vulkan_context()
                .context("missing Vulkan context")?;
            context.begin_offscreen_frame()
        };
        unsafe { get_internal_gl() }
            .quad_gl
            .render_pass(Some(targets[frame_slot].input().render_pass));
        let [r, g, b] = crate::vulkan_encode::probe_color(frame);
        clear_background(Color::from_rgba(r, g, b, 255));
        yuvs[frame_slot].convert(&targets[frame_slot].output());
        copy_to_source(
            &yuvs[frame_slot],
            encoder.nv12_raw(slot),
            encoder.copy_semaphore_raw(slot),
            width,
            height,
        )?;
        encoder
            .submit_encode_slot(slot, frame, frame % 20 == 0)
            .context("Vulkan probe submit failed")?;
    }
    while encoder.encoded_in_flight() > 0 {
        let (_, data, _) = encoder
            .collect_encoded()
            .context("Vulkan probe drain failed")?;
        output.write_all(&data)?;
    }
    if let Some(context) = miniquad_context().vulkan_context() {
        context.wait_offscreen_idle();
    }
    drop(output);
    crate::vulkan_encode::verify_probe(
        &init.ffmpeg,
        &probe,
        init.params.config.fps,
        init.dimensions.0,
        init.dimensions.1,
        codec,
    )
}

async fn create_scene(
    init: &WorkerInit,
    clock: &Rc<RefCell<f64>>,
    targets: Rc<Vec<Rc<MSRenderTarget>>>,
    mst_slot: Rc<Cell<usize>>,
) -> Result<Main> {
    *clock.borrow_mut() = 0.0;
    let fs = fs::fs_from_file(&init.params.path)?;
    let mut config = init.params.config.to_config();
    config.mods = prpr::config::Mods::AUTOPLAY;
    config.interactive = false;
    config.volume_music = 0.0;
    config.volume_sfx = 0.0;
    let player = crate::render::build_player(&init.params.config).await?;
    let tm = TimeManager::manual(Box::new({
        let clock = Rc::clone(clock);
        move || *clock.borrow()
    }));
    let mut scene = Main::new(
        Box::new(
            LoadingScene::new(
                GameMode::Normal,
                init.params.info.clone(),
                config,
                fs,
                Some(player),
                None,
                None,
            )
            .await?,
        ),
        tm,
        move || Some(targets[mst_slot.get()].input()),
    )
    .await?;
    scene.top_level = false;
    scene.viewport = Some((0, 0, init.dimensions.0 as _, init.dimensions.1 as _));
    scene.update()?;
    Ok(scene)
}

#[derive(Clone, Copy)]
enum Stage {
    Update,
    Render,
    Yuv,
    Copy,
    Wait,
}

struct FrameProfile {
    enabled: bool,
    stages: [Duration; 5],
}

impl FrameProfile {
    fn new(enabled: bool) -> Self {
        Self {
            enabled,
            stages: [Duration::ZERO; 5],
        }
    }

    fn measure<T>(&mut self, stage: Stage, action: impl FnOnce() -> T) -> T {
        if !self.enabled {
            return action();
        }
        let start = Instant::now();
        let result = action();
        self.stages[stage as usize] += start.elapsed();
        result
    }

    fn report(&self, frames: u64, elapsed: Duration) {
        if !self.enabled {
            return;
        }
        let [update, render, yuv, copy, wait] = self.stages.map(|value| value.as_secs_f64());
        eprintln!("[worker-profile] frames={frames} total={:.3}s update={update:.3}s render={render:.3}s yuv={yuv:.3}s copy={copy:.3}s wait_slot={wait:.3}s", elapsed.as_secs_f64());
    }
}

#[cfg(test)]
mod tests {
    use super::{worker_keyframe_interval, worker_profiling};

    #[test]
    fn keyframe_interval_falls_back_to_fps_times_two() {
        assert_eq!(worker_keyframe_interval(0, 60), 120);
        assert_eq!(worker_keyframe_interval(0, 24), 48);
        assert_eq!(worker_keyframe_interval(0, 1), 2);
        // Never 0, even for a degenerate fps, so the modulo stays valid.
        assert_eq!(worker_keyframe_interval(0, 0), 1);
    }

    #[test]
    fn keyframe_interval_prefers_prepared_value() {
        assert_eq!(worker_keyframe_interval(1, 60), 1);
        assert_eq!(worker_keyframe_interval(180, 60), 180);
        assert_eq!(worker_keyframe_interval(600, 30), 600);
    }

    #[test]
    fn profiling_is_settings_or_environment() {
        // Off only when neither Settings nor the env var asks for it.
        assert!(!worker_profiling(false, false));
        assert!(worker_profiling(true, false));
        assert!(worker_profiling(false, true));
        assert!(worker_profiling(true, true));
    }
}
