use super::{
    mux::{MuxConfig, OutputMux},
    prepare::PreparedRender,
    progress::Progress,
    protocol::{segment_path, Event, Segment},
    settings::MultiGpuSettings,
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
/// Default preflight timeout; `MultiGpuSettings::default()` reads this value.
pub(super) const PREFLIGHT_TIMEOUT: Duration = Duration::from_secs(60);

/// Wait budget for every worker to finish its start-up probe, from the user's
/// `preflightTimeoutSeconds`. Sanitized settings clamp it to 10..=600 s; the
/// `.max(1)` floor keeps a hand-built value usable.
fn preflight_timeout(settings: &MultiGpuSettings) -> Duration {
    Duration::from_secs(settings.preflight_timeout_seconds.max(1) as u64)
}

/// Coordinates process lifetime, scheduling decisions and completed segments.
/// Encoding and mux I/O run in their own modules/threads.
struct Coordinator {
    prepared: PreparedRender,
    schedule: RenderSchedule,
    progress: Progress,
    ready: Vec<bool>,
    started: Instant,
    preflight_timeout: Duration,
    progress_step: u64,
    next_progress_log: u64,
    progress_logged_at: Instant,
}

impl PreparedRender {
    pub(crate) fn run(
        self,
        output: &Path,
        audio: &Path,
        finish_audio: &mut dyn FnMut() -> Result<()>,
    ) -> Result<()> {
        let mux = OutputMux::new(MuxConfig {
            ffmpeg: self.ffmpeg.clone(),
            output: output.to_owned(),
            audio: audio.to_owned(),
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
        let device_count = prepared.workers.len();
        let schedule = RenderSchedule::new_with_settings(
            prepared.total,
            prepared.params.config.fps as u64,
            device_count,
            prepared.schedule,
        );
        let preflight_timeout = preflight_timeout(&prepared.params.multi_gpu_settings);
        let progress = Progress::new(prepared.total, prepared.device_names.clone());
        let progress_step = (prepared.total / 10).max(1);
        Self {
            prepared,
            schedule,
            progress,
            ready: vec![false; device_count],
            started: Instant::now(),
            preflight_timeout,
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
        info!(
            "Multi-GPU: {} devices, primary sample + parallel regions started; live rates rebalance the tail",
            self.prepared.workers.len()
        );
        crate::ipc::client::send(IPCEvent::StartRender(self.prepared.total));
        self.progress
            .publish(&self.prepared.workers, &self.schedule);
        while !self.progress.is_complete() {
            self.receive_event()?;
            self.check_workers()?;
            self.settle_auxiliaries();
            self.assign_idle()?;
            self.progress
                .publish(&self.prepared.workers, &self.schedule);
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
    /// flight across all devices, every 10% of the output. The log dashboard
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
            return Ok(()); // stopped worker's queued events
        };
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
            Event::Failed(error) if index == PRIMARY => bail!("primary GPU failed: {error}"),
            Event::Failed(error) => self.stop_auxiliary(index, &error),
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
            std::fs::metadata(segment_path(
                self.prepared.directory.path(),
                job,
                &self.prepared.params.config.video_codec
            ))?
            .len()
                > 0,
            "empty GPU segment"
        );
        let worker = self.prepared.workers[index]
            .as_mut()
            .context("missing completed worker")?;
        let elapsed = worker.complete(job, seconds)?;
        self.progress.commit(index, job, elapsed)?;
        let rate = job.len() as f64 / seconds.max(1e-9);
        self.schedule.completed(index, rate, preparation);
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
            self.ready.iter().all(|r| *r) || self.started.elapsed() < self.preflight_timeout,
            "GPU encode/decode test timed out"
        );
        self.prepared.workers[PRIMARY]
            .as_mut()
            .context("primary GPU unavailable")?
            .poll_alive()?;
        let mut failed = None;
        for index in 1..self.prepared.workers.len() {
            if let Some(worker) = self.prepared.workers[index].as_mut() {
                if let Err(error) = worker.poll_alive() {
                    failed = Some((index, format!("{error:#}")));
                    break;
                }
            }
        }
        if let Some((index, error)) = failed {
            self.stop_auxiliary(index, &error);
        }
        Ok(())
    }

    fn schedule_inputs(&self) -> (Vec<f64>, Vec<u64>) {
        let live_rates = self
            .prepared
            .workers
            .iter()
            .map(|worker| worker.as_ref().map_or(0.0, |worker| worker.fps))
            .collect();
        let active_remaining = self
            .prepared
            .workers
            .iter()
            .map(|worker| {
                worker
                    .as_ref()
                    .and_then(|worker| worker.active.as_ref())
                    .map_or(0, |active| active.job.len().saturating_sub(active.frames))
            })
            .collect();
        (live_rates, active_remaining)
    }

    fn assign_idle(&mut self) -> Result<()> {
        for index in 0..self.prepared.workers.len() {
            if !self.ready[index] {
                continue;
            }
            let idle = self.prepared.workers[index]
                .as_ref()
                .is_some_and(|worker| worker.active.is_none());
            if !idle {
                continue;
            }
            let (live_rates, active_remaining) = self.schedule_inputs();
            let Some(job) = self
                .schedule
                .next_job(index, &live_rates, &active_remaining)
            else {
                continue;
            };
            if let Err(error) = self.assign(index, job.into()) {
                if index == PRIMARY {
                    return Err(error);
                }
                self.stop_auxiliary(index, &format!("{error:#}"));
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

    /// Drop auxiliary workers once the scheduler has no more work for them.
    /// A running block is always allowed to finish on its device: the
    /// scheduler sizes blocks to a couple of seconds, so cancelling one to
    /// re-render it elsewhere would cost more in a scene pre-roll than the
    /// wait it saves.
    fn settle_auxiliaries(&mut self) {
        for index in 1..self.prepared.workers.len() {
            if self.schedule.device_running(index) {
                continue;
            }
            if let Some(worker) = self.prepared.workers[index].take() {
                debug_assert!(worker.active.is_none());
                drop(worker);
                self.progress.changed();
            }
        }
    }

    fn stop_auxiliary(&mut self, index: usize, reason: &str) {
        if index == PRIMARY || index >= self.prepared.workers.len() {
            return;
        }
        let Some(mut worker) = self.prepared.workers[index].take() else {
            return;
        };
        let active = worker.active.take();
        self.schedule.stop_device(index);
        if let Some(active) = &active {
            self.progress.add_busy(index, active.started.elapsed());
        }
        drop(worker);
        self.ready[index] = true; // a failed device no longer participates in preflight
        self.progress.changed();
        info!(
            "Multi-GPU: GPU {} stopped: {}; returning {} frames from the uncommitted block to {}",
            index,
            reason,
            active.map_or(0, |active| active.job.len()),
            self.prepared.device_names[PRIMARY]
        );
    }

    fn stop_workers(&mut self) {
        for worker in &mut self.prepared.workers {
            drop(worker.take());
        }
    }

    fn log_worker_errors(&mut self) {
        self.stop_workers();
        for index in 0..self.prepared.workers.len() {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preflight_timeout_follows_settings_with_60s_default() {
        let defaults = MultiGpuSettings::default();
        assert_eq!(preflight_timeout(&defaults), Duration::from_secs(60));
        assert_eq!(preflight_timeout(&defaults), PREFLIGHT_TIMEOUT);

        let mut settings = MultiGpuSettings::default();
        settings.preflight_timeout_seconds = 10;
        assert_eq!(preflight_timeout(&settings), Duration::from_secs(10));
        settings.preflight_timeout_seconds = 600;
        assert_eq!(preflight_timeout(&settings), Duration::from_secs(600));

        // Sanitized values clamp to the supported 10..=600 s range.
        settings.preflight_timeout_seconds = 0;
        assert_eq!(
            preflight_timeout(&settings.clone().sanitized()),
            Duration::from_secs(10)
        );
        settings.preflight_timeout_seconds = 9_999;
        assert_eq!(
            preflight_timeout(&settings.clone().sanitized()),
            Duration::from_secs(600)
        );

        // A hand-built unsanitized value never yields a zero wait.
        settings.preflight_timeout_seconds = 0;
        assert_eq!(preflight_timeout(&settings), Duration::from_secs(1));
    }
}
