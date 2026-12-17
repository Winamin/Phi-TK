use super::{
    mux::{MuxConfig, OutputMux},
    prepare::PreparedRender,
    progress::Progress,
    protocol::{segment_path, Event, Segment},
};
use crate::{multi_gpu_schedule::RenderSchedule, render::IPCEvent};
use anyhow::{bail, ensure, Context, Result};
use macroquad::prelude::{info, warn};
use std::{
    path::Path,
    sync::mpsc,
    time::{Duration, Instant},
};

const PRIMARY: usize = 0;
const HELPER: usize = 1;
const PREFLIGHT_TIMEOUT: Duration = Duration::from_secs(60);

/// Coordinates process lifetime, scheduling decisions and completed segments.
/// Encoding and mux I/O run in their own modules/threads.
struct Coordinator {
    prepared: PreparedRender,
    schedule: RenderSchedule,
    progress: Progress,
    ready: [bool; 2],
    started: Instant,
    progress_step: u64,
    next_progress_log: u64,
    progress_logged_at: Instant,
}

impl PreparedRender {
    pub(crate) fn run(
        self,
        output: &Path,
        audio: &Path,
        audio_args: &str,
        finish_audio: &mut dyn FnMut() -> Result<()>,
    ) -> Result<()> {
        let mux = OutputMux::new(MuxConfig {
            ffmpeg: self.ffmpeg.clone(),
            output: output.to_owned(),
            audio: audio.to_owned(),
            audio_args: audio_args.to_owned(),
            params: self.params.clone(),
            total: self.total,
            directory: self.directory.path().to_owned(),
        });
        let mut coordinator = Coordinator::new(self);
        let result = coordinator.run(mux, finish_audio);
        if result.is_err() {
            coordinator.log_worker_errors();
        }
        result
    }
}

impl Coordinator {
    fn new(prepared: PreparedRender) -> Self {
        let schedule = RenderSchedule::new(prepared.total, prepared.params.config.fps as u64);
        let progress = Progress::new(prepared.total, prepared.device_names.clone());
        let progress_step = (prepared.total / 10).max(1);
        Self {
            prepared,
            schedule,
            progress,
            ready: [false; 2],
            started: Instant::now(),
            progress_step,
            next_progress_log: progress_step,
            progress_logged_at: Instant::now(),
        }
    }

    fn run(
        &mut self,
        mut mux: OutputMux,
        finish_audio: &mut dyn FnMut() -> Result<()>,
    ) -> Result<()> {
        info!("Multi-GPU: primary sample + helper half started; live rates rebalance the tail");
        crate::ipc::client::send(IPCEvent::StartRender(self.prepared.total));
        self.progress.publish(&self.prepared.workers, &self.schedule);
        while !self.progress.is_complete() {
            self.receive_event()?;
            self.check_workers()?;
            self.settle_helper();
            self.assign_idle()?;
            self.progress.publish(&self.prepared.workers, &self.schedule);
            mux.pump(self.schedule.mux_ready, &self.progress.jobs, finish_audio)?;
            self.log_progress();
        }
        self.progress.validate()?;
        self.progress.report(self.started.elapsed());
        self.stop_workers();
        mux.finish()?;
        info!(
            "Multi-GPU: completed {} frames in {:.2}s including preflight + mux",
            self.prepared.total,
            self.started.elapsed().as_secs_f64()
        );
        Ok(())
    }

    /// Emit the single-GPU `Rendering:` progress shape from frames actually in
    /// flight across both devices, every 10% of the output. The log dashboard
    /// reconstructs its progress chart from these lines.
    fn log_progress(&mut self) {
        let done = self.progress.visible_frames(&self.prepared.workers);
        if done == 0 || (done < self.next_progress_log && done < self.prepared.total) {
            return;
        }
        let p = (done as f64 / self.prepared.total.max(1) as f64).clamp(0.0, 1.0);
        let pct = (p * 100.0).ceil() as i32;
        let fill = (p * 20.0).round() as usize;
        info!(
            "Rendering: [{}{}] {:>3}% | Time: {:.2}s | Frames: {}/{}",
            "█".repeat(fill),
            " ".repeat(20 - fill),
            pct,
            self.progress_logged_at.elapsed().as_secs_f32(),
            done,
            self.prepared.total
        );
        self.progress_logged_at = Instant::now();
        self.next_progress_log = done.saturating_add(self.progress_step);
    }

    fn receive_event(&mut self) -> Result<()> {
        match self.prepared.rx.recv_timeout(Duration::from_millis(100)) {
            Ok((index, event)) => self.handle_event(index, event),
            Err(mpsc::RecvTimeoutError::Timeout) => Ok(()),
            Err(mpsc::RecvTimeoutError::Disconnected) => bail!("GPU worker events disconnected"),
        }
    }

    fn handle_event(&mut self, index: usize, event: Event) -> Result<()> {
        ensure!(
            index < self.prepared.workers.len(),
            "invalid GPU event source"
        );
        let worker = self.prepared.workers[index].as_mut();
        let Some(worker) = worker else {
            return Ok(());
        }; // stopped worker's queued events
        worker.last_event = Instant::now();
        match event {
            Event::Ready { device, probed } => {
                ensure!(!self.ready[index], "duplicate worker readiness event");
                self.ready[index] = true;
                info!(
                    "Multi-GPU: GPU {} {} ready at {:.3}s (decode probe: {})",
                    index,
                    device,
                    self.started.elapsed().as_secs_f64(),
                    probed
                );
            }
            Event::Progress {
                job,
                frames,
                seconds,
            } => {
                worker.update_progress(job, frames, seconds)?;
                self.progress.changed();
            }
            Event::Complete {
                job,
                preparation,
                seconds,
            } => self.complete(index, job, preparation, seconds)?,
            Event::Failed(error) if index == HELPER => self.stop_helper(&error),
            Event::Failed(error) => bail!("primary GPU failed: {error}"),
        }
        Ok(())
    }

    fn complete(
        &mut self,
        index: usize,
        job: Segment,
        preparation: f64,
        seconds: f64,
    ) -> Result<()> {
        ensure!(
            seconds.is_finite() && seconds > 0.0,
            "invalid GPU segment duration"
        );
        ensure!(
            std::fs::metadata(segment_path(self.prepared.directory.path(), job))?.len() > 0,
            "empty GPU segment"
        );
        let worker = self.prepared.workers[index]
            .as_mut()
            .context("missing completed worker")?;
        let elapsed = worker.complete(job, seconds)?;
        self.progress.commit(index, job, elapsed)?;
        let rate = job.len() as f64 / seconds.max(1e-9);
        if index == PRIMARY {
            self.schedule.primary_completed(rate, preparation);
        } else {
            self.schedule.helper_completed(rate, preparation);
        }
        info!(
            "Multi-GPU: GPU {} segment [{}..{}) {:.1} fps, pre-roll {:.2}s, total {}/{}",
            index,
            job.start,
            job.end,
            rate,
            preparation,
            self.progress.completed(),
            self.prepared.total
        );
        Ok(())
    }

    fn check_workers(&mut self) -> Result<()> {
        ensure!(
            self.ready.iter().all(|r| *r) || self.started.elapsed() < PREFLIGHT_TIMEOUT,
            "GPU encode/decode test timed out"
        );
        self.prepared.workers[PRIMARY]
            .as_mut()
            .context("primary GPU unavailable")?
            .poll_alive()?;
        if let Some(worker) = self.prepared.workers[HELPER].as_mut() {
            if let Err(error) = worker.poll_alive() {
                self.stop_helper(&format!("{error:#}"));
            }
        }
        Ok(())
    }

    fn assign_idle(&mut self) -> Result<()> {
        let primary_fps = self.prepared.workers[PRIMARY]
            .as_ref()
            .map_or(0.0, |w| w.fps);
        let helper_fps = self.prepared.workers[HELPER]
            .as_ref()
            .map_or(0.0, |w| w.fps);
        let helper_remaining = self.prepared.workers[HELPER]
            .as_ref()
            .and_then(|w| w.active.as_ref())
            .map_or(0, |a| a.job.len().saturating_sub(a.frames));
        if self.ready[PRIMARY]
            && self.prepared.workers[PRIMARY]
                .as_ref()
                .is_some_and(|w| w.active.is_none())
        {
            if let Some(job) =
                self.schedule
                    .next_primary(primary_fps, helper_fps, helper_remaining)
            {
                self.assign(PRIMARY, job.into())?;
            }
        }
        if self.ready[HELPER] {
            let primary_remaining = self.prepared.workers[PRIMARY]
                .as_ref()
                .and_then(|w| w.active.as_ref())
                .map_or(0, |a| a.job.len().saturating_sub(a.frames));
            if let Some(helper) = self.prepared.workers[HELPER]
                .as_ref()
                .filter(|w| w.active.is_none())
            {
                if let Some(job) =
                    self.schedule
                        .next_helper(helper.fps, primary_fps, primary_remaining)
                {
                    if let Err(error) = self.assign(HELPER, job.into()) {
                        self.stop_helper(&format!("{error:#}"));
                    }
                }
            }
        }
        Ok(())
    }

    fn assign(&mut self, index: usize, job: Segment) -> Result<()> {
        self.prepared.workers[index]
            .as_mut()
            .context("GPU unavailable for assignment")?
            .assign(job)?;
        self.progress.changed();
        info!(
            "Multi-GPU: assigned GPU {} [{}..{}) at {:.3}s",
            index,
            job.start,
            job.end,
            self.started.elapsed().as_secs_f64()
        );
        Ok(())
    }

    /// Drop the helper process once the scheduler has no more work for it.
    /// A running helper block is always allowed to finish on the helper: the
    /// scheduler sizes blocks to a couple of seconds, so cancelling one to
    /// re-render it on the primary would cost more in a scene pre-roll than
    /// the wait it saves.
    fn settle_helper(&mut self) {
        if self.schedule.helper_running() {
            return;
        }
        if let Some(helper) = self.prepared.workers[HELPER].take() {
            debug_assert!(helper.active.is_none());
            drop(helper);
            self.progress.changed();
        }
    }

    fn stop_helper(&mut self, reason: &str) {
        let Some(mut worker) = self.prepared.workers[HELPER].take() else {
            return;
        };
        let active = worker.active.take();
        self.schedule
            .stop_helper(active.as_ref().map(|a| a.job.start));
        if let Some(active) = &active {
            self.progress.add_busy(HELPER, active.started.elapsed());
        }
        drop(worker);
        self.ready[HELPER] = true; // a failed helper no longer participates in preflight
        self.progress.changed();
        info!("Multi-GPU: helper stopped: {}; returning {} frames from the uncommitted block to NVIDIA",
            reason, active.map_or(0, |a| a.job.len()));
    }

    fn stop_workers(&mut self) {
        for worker in &mut self.prepared.workers {
            drop(worker.take());
        }
    }

    fn log_worker_errors(&mut self) {
        self.stop_workers();
        for index in 0..2 {
            if let Ok(log) = std::fs::read_to_string(
                self.prepared
                    .directory
                    .path()
                    .join(format!("worker-{index}.log")),
            ) {
                let tail = log
                    .chars()
                    .rev()
                    .take(6000)
                    .collect::<String>()
                    .chars()
                    .rev()
                    .collect::<String>();
                warn!("Multi-GPU worker {}: {}", index, tail);
            }
        }
    }
}
