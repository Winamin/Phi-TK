use super::protocol::{segment_path, Segment};
use crate::render::{cmd_hidden, RenderParams};
use anyhow::{ensure, Context, Result};
use macroquad::prelude::info;
use std::{
    collections::BTreeMap,
    fs::File,
    io::{BufReader, BufWriter, Write},
    path::PathBuf,
    process::{Child, Stdio},
    sync::mpsc,
};

pub(super) struct MuxConfig {
    pub ffmpeg: String,
    pub output: PathBuf,
    pub audio: PathBuf,
    pub params: RenderParams,
    pub total: u64,
    pub directory: PathBuf,
}

/// Enqueue only contiguous, completed segments. A writer thread handles pipe
/// backpressure, leaving the coordinator free to service workers and cancel.
pub(super) struct OutputMux {
    config: MuxConfig,
    stream: Option<MuxStream>,
    next: u64,
}

impl OutputMux {
    pub fn new(config: MuxConfig) -> Self {
        Self {
            config,
            stream: None,
            next: 0,
        }
    }

    pub fn pump(
        &mut self,
        allowed: bool,
        completed: &BTreeMap<u64, Segment>,
        finish_audio: &mut dyn FnMut() -> Result<()>,
    ) -> Result<()> {
        if self.stream.is_none() && allowed && completed.contains_key(&self.next) {
            finish_audio()?;
            self.stream = Some(MuxStream::start(&self.config)?);
            info!("Multi-GPU: streaming mux started");
        }
        if let Some(stream) = self.stream.as_mut() {
            while let Some(job) = completed.get(&self.next).copied() {
                stream.push(job)?;
                self.next = job.end;
            }
        }
        Ok(())
    }

    pub fn finish(mut self) -> Result<()> {
        ensure!(
            self.next == self.config.total,
            "mux did not receive every frame"
        );
        self.stream
            .take()
            .context("multi-GPU mux never started")?
            .finish()
    }
}

struct MuxStream {
    child: Child,
    jobs: Option<mpsc::Sender<Segment>>,
    writer: Option<std::thread::JoinHandle<Result<()>>>,
    stderr: Option<std::thread::JoinHandle<String>>,
}

impl Drop for MuxStream {
    fn drop(&mut self) {
        let _ = self.child.kill();
        drop(self.jobs.take());
        if let Some(writer) = self.writer.take() {
            let _ = writer.join();
        }
        let _ = self.child.wait();
        if let Some(stderr) = self.stderr.take() {
            let _ = stderr.join();
        }
    }
}

impl MuxStream {
    fn start(config: &MuxConfig) -> Result<Self> {
        let audio = config.params.config.audio_format.to_lowercase();
        let format = if config.params.config.video && audio != "flac" && audio != "opus" {
            "mov"
        } else {
            "mp4"
        };
        let hevc = config.params.config.video_codec == "hevc";
        let input_format = if hevc { "hevc" } else { "h264" };
        let tag = if hevc { "hev1" } else { "avc3" };
        let mut child = cmd_hidden(&config.ffmpeg)
            .args(["-v", "error", "-y", "-f", input_format, "-r"])
            .arg(config.params.config.fps.to_string())
            .args(["-i", "pipe:0", "-i"])
            .arg(&config.audio)
            .args([
                "-c:a", "copy", "-c:v", "copy", "-tag:v", tag, "-map", "0:v:0", "-map",
                "1:a:0", "-t",
            ])
            .arg(format!(
                "{:.9}",
                config.total as f64 / config.params.config.fps as f64
            ))
            .args(["-f", format])
            .arg(&config.output)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()?;
        let input = child.stdin.take().context("missing ffmpeg stdin")?;
        let stderr = crate::render::drain_stderr(child.stderr.take().unwrap());
        let mut stream = Self {
            child,
            jobs: None,
            writer: None,
            stderr: Some(stderr),
        };
        let (jobs, rx) = mpsc::channel::<Segment>();
        let directory = config.directory.clone();
        let codec = config.params.config.video_codec.clone();
        stream.writer = Some(
            std::thread::Builder::new()
                .name("gpu-mux-writer".to_owned())
                .spawn(move || -> Result<()> {
                    let mut input = BufWriter::with_capacity(1 << 20, input);
                    while let Ok(job) = rx.recv() {
                        let file = File::open(segment_path(&directory, job, &codec))?;
                        let mut segment = BufReader::with_capacity(1 << 20, file);
                        std::io::copy(&mut segment, &mut input)?;
                    }
                    input.flush()?;
                    Ok(())
                })?,
        );
        stream.jobs = Some(jobs);
        Ok(stream)
    }

    fn push(&mut self, job: Segment) -> Result<()> {
        self.jobs
            .as_ref()
            .context("multi-GPU mux writer closed")?
            .send(job)
            .map_err(|_| anyhow::anyhow!("multi-GPU mux writer stopped"))
    }

    fn finish(mut self) -> Result<()> {
        drop(self.jobs.take());
        self.writer
            .take()
            .context("missing mux writer")?
            .join()
            .map_err(|_| anyhow::anyhow!("multi-GPU mux writer panicked"))??;
        let status = self.child.wait()?;
        let log = self.stderr.take().unwrap().join().unwrap_or_default();
        ensure!(status.success(), "multi-GPU mux failed: {log}");
        Ok(())
    }
}
