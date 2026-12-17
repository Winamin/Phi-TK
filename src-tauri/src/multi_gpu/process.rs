use super::protocol::{Event, Request, Segment, WorkerInit};
use crate::render::cmd_hidden;
use anyhow::{bail, ensure, Context, Result};
use std::{
    fs::File,
    io::{BufRead, BufReader, Write},
    process::{Child, ChildStdin, Stdio},
    sync::mpsc,
    time::{Duration, Instant},
};
pub(super) struct Active {
    pub(super) job: Segment,
    pub(super) frames: u64,
    pub(super) seconds: f64,
    /// When the coordinator handed this job to the worker; used to report how
    /// much of the render wall time each GPU actually had work assigned.
    pub(super) started: Instant,
}
pub(super) struct Worker {
    child: Child,
    input: ChildStdin,
    pub(super) active: Option<Active>,
    pub(super) fps: f64,
    pub(super) last_event: Instant,
}
impl Drop for Worker {
    fn drop(&mut self) {
        // The coordinator also drops this on fallback/error. Never detach a GPU
        // worker with a pending Vulkan submission. Process exit releases it.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
impl Worker {
    pub(super) fn update_progress(
        &mut self,
        job: Segment,
        frames: u64,
        seconds: f64,
    ) -> Result<()> {
        let active = self
            .active
            .as_mut()
            .context("GPU progress without an assignment")?;
        ensure!(
            active.job == job && frames >= active.frames && frames <= job.len(),
            "invalid GPU progress range"
        );
        ensure!(
            seconds.is_finite() && seconds >= active.seconds,
            "invalid GPU progress duration"
        );
        active.frames = frames;
        active.seconds = seconds;
        if frames > 0 && seconds > 0.0 {
            self.observe_rate(frames as f64 / seconds, 0.5);
        }
        Ok(())
    }

    pub(super) fn complete(&mut self, job: Segment, seconds: f64) -> Result<Duration> {
        ensure!(
            self.active.as_ref().is_some_and(|a| a.job == job),
            "unexpected GPU segment completion"
        );
        let active = self.active.take().unwrap();
        self.observe_rate(job.len() as f64 / seconds, 0.6);
        Ok(active.started.elapsed())
    }

    fn observe_rate(&mut self, rate: f64, weight: f64) {
        self.fps = if self.fps == 0.0 {
            rate
        } else {
            self.fps * (1.0 - weight) + rate * weight
        };
    }

    pub(super) fn spawn(
        init: &WorkerInit,
        index: usize,
        events: mpsc::Sender<(usize, Event)>,
    ) -> Result<Self> {
        // The loader filters ICD manifests before miniquad chooses its first
        // adapter. The child verifies the actual vendor AND device ID.
        let driver = match init.device.vendor_id {
            0x10de => "*nv*",
            0x1002 => "*amd*,*radeon*",
            _ => bail!("no isolated Vulkan driver selector for this vendor"),
        };
        let log = File::create(init.directory.join(format!("worker-{index}.log")))?;
        let mut child = cmd_hidden(std::env::current_exe()?)
            .arg("render-worker")
            .arg(
                std::env::args()
                    .nth(2)
                    .context("missing assets directory")?,
            )
            .env("VK_LOADER_DRIVERS_SELECT", driver)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::from(log))
            .spawn()?;
        let input = child.stdin.take().context("missing worker stdin")?;
        let output = child.stdout.take().context("missing worker stdout")?;
        let mut worker = Self {
            child,
            input,
            active: None,
            fps: 0.0,
            last_event: Instant::now(),
        };
        // Install the kill-on-drop owner before any fallible I/O/thread spawn.
        serde_json::to_writer(&mut worker.input, init)?;
        writeln!(worker.input)?;
        worker.input.flush()?;
        std::thread::Builder::new()
            .name(format!("gpu-{index}-events"))
            .spawn(move || {
                for line in BufReader::new(output).lines() {
                    let Ok(line) = line else { break };
                    if let Ok(event) = serde_json::from_str::<Event>(&line) {
                        if events.send((index, event)).is_err() {
                            return;
                        }
                    }
                }
                let _ = events.send((index, Event::Failed("renderer process exited".into())));
            })?;
        Ok(worker)
    }
    pub(super) fn assign(&mut self, job: Segment) -> Result<()> {
        ensure!(
            self.active.is_none(),
            "GPU already has an active assignment"
        );
        self.active = Some(Active {
            job,
            frames: 0,
            seconds: 0.0,
            started: Instant::now(),
        });
        self.last_event = Instant::now();
        // Record ownership before I/O so a broken command pipe returns this
        // entire range to the primary, including a partially written request.
        serde_json::to_writer(&mut self.input, &Request::Render(job))?;
        writeln!(self.input)?;
        self.input.flush()?;
        Ok(())
    }
    pub(super) fn poll_alive(&mut self) -> Result<()> {
        if let Some(status) = self.child.try_wait()? {
            bail!("GPU worker exited: {status}");
        }
        ensure!(
            self.active.is_none() || self.last_event.elapsed() < Duration::from_secs(30),
            "GPU worker stopped reporting progress"
        );
        Ok(())
    }
}
