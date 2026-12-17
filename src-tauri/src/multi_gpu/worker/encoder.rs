use crate::vulkan_video::VideoContext;
use anyhow::{ensure, Context, Result};
use std::{
    collections::VecDeque,
    fs::File,
    io::{BufWriter, Write},
    path::Path,
    sync::mpsc,
    thread::{self, JoinHandle},
};

const MAX_IN_FLIGHT: usize = 4;

// The context is used exclusively on the encoder thread after construction.
struct SendVideoContext(VideoContext);
unsafe impl Send for SendVideoContext {}

struct Frame {
    index: u64,
    source_slot: usize,
    force_keyframe: bool,
}

enum Command {
    Frame(Frame),
    Flush,
}

struct EncodedFrame {
    index: u64,
    source_slot: usize,
    data: Vec<u8>,
}

/// Owns the encoder thread and its ordered result channel. Dropping a failed
/// render closes the command channel and joins the thread as well.
pub(super) struct EncoderPipeline {
    commands: Option<mpsc::Sender<Command>>,
    results: mpsc::Receiver<Result<EncodedFrame>>,
    thread: Option<JoinHandle<()>>,
    sources: Vec<u64>,
    copy_semaphores: Vec<u64>,
}

impl EncoderPipeline {
    pub(super) fn new(context: VideoContext) -> Result<Self> {
        let sources = (0..context.source_count())
            .map(|slot| context.nv12_raw(slot))
            .collect();
        let copy_semaphores = (0..context.source_count())
            .map(|slot| context.copy_semaphore_raw(slot))
            .collect();
        let (commands, command_rx) = mpsc::channel();
        let (result_tx, results) = mpsc::channel();
        let context = SendVideoContext(context);
        let thread = thread::Builder::new()
            .name("worker-encoder".into())
            .spawn(move || {
                if let Err(error) = encode_loop(context, command_rx, &result_tx) {
                    let _ = result_tx.send(Err(error));
                }
            })?;
        Ok(Self {
            commands: Some(commands),
            results,
            thread: Some(thread),
            sources,
            copy_semaphores,
        })
    }

    pub(super) fn segment(&mut self, path: &Path, frames: u64) -> Result<SegmentEncoder<'_>> {
        let free = (0..self.sources.len()).collect();
        let output = BufWriter::with_capacity(1 << 20, File::create(path)?);
        Ok(SegmentEncoder {
            pipeline: self,
            output,
            free,
            submitted: 0,
            written: 0,
            frames,
        })
    }

    fn send(&self, command: Command) -> Result<()> {
        self.commands
            .as_ref()
            .context("worker encoder stopped")?
            .send(command)
            .context("worker encoder command channel closed")
    }

    pub(super) fn finish(mut self) -> Result<()> {
        self.join()
    }

    fn join(&mut self) -> Result<()> {
        // The worker drains before acknowledging each segment. On an error,
        // flush outstanding submissions before letting their resources go.
        if let Some(commands) = self.commands.take() {
            let _ = commands.send(Command::Flush);
            drop(commands);
        }
        if let Some(thread) = self.thread.take() {
            thread
                .join()
                .map_err(|_| anyhow::anyhow!("worker encoder thread panicked"))?;
        }
        Ok(())
    }
}

impl Drop for EncoderPipeline {
    fn drop(&mut self) {
        let _ = self.join();
    }
}

/// One segment owns source-slot reuse, output ordering and encoder draining.
/// Results have one FIFO producer, so no per-frame sorting or tree allocation
/// is needed. An unexpected index is an error instead of a buffered gap.
pub(super) struct SegmentEncoder<'a> {
    pipeline: &'a mut EncoderPipeline,
    output: BufWriter<File>,
    free: VecDeque<usize>,
    submitted: u64,
    written: u64,
    frames: u64,
}

impl SegmentEncoder<'_> {
    pub(super) fn acquire(&mut self) -> Result<usize> {
        while let Ok(result) = self.pipeline.results.try_recv() {
            self.accept(result?)?;
        }
        if self.free.is_empty() {
            self.receive()?;
        }
        self.free.pop_front().context("no free encoder image")
    }

    pub(super) fn source_image(&self, slot: usize) -> u64 {
        self.pipeline.sources[slot]
    }

    pub(super) fn copy_semaphore(&self, slot: usize) -> u64 {
        self.pipeline.copy_semaphores[slot]
    }

    pub(super) fn submit(&mut self, slot: usize, force_keyframe: bool) -> Result<()> {
        ensure!(self.submitted < self.frames, "too many frames submitted");
        self.pipeline.send(Command::Frame(Frame {
            index: self.submitted,
            source_slot: slot,
            force_keyframe,
        }))?;
        self.submitted += 1;
        Ok(())
    }

    pub(super) fn written(&self) -> u64 {
        self.written
    }

    pub(super) fn finish(mut self) -> Result<()> {
        ensure!(
            self.submitted == self.frames,
            "incomplete submitted segment"
        );
        self.pipeline.send(Command::Flush)?;
        while self.written < self.frames {
            self.receive()?;
        }
        self.output.flush()?;
        Ok(())
    }

    fn receive(&mut self) -> Result<()> {
        let frame = self
            .pipeline
            .results
            .recv()
            .context("Vulkan encode result channel closed")??;
        self.accept(frame)
    }

    fn accept(&mut self, frame: EncodedFrame) -> Result<()> {
        ensure!(
            frame.index == self.written,
            "out-of-order Vulkan frame: expected {}, received {}",
            self.written,
            frame.index
        );
        self.output.write_all(&frame.data)?;
        self.free.push_back(frame.source_slot);
        self.written += 1;
        Ok(())
    }
}

fn encode_loop(
    mut context: SendVideoContext,
    commands: mpsc::Receiver<Command>,
    results: &mpsc::Sender<Result<EncodedFrame>>,
) -> Result<()> {
    while let Ok(command) = commands.recv() {
        match command {
            Command::Frame(frame) => {
                if context.0.encoded_in_flight() >= MAX_IN_FLIGHT {
                    collect_frame(&mut context.0, results)?;
                }
                context
                    .0
                    .submit_encode_slot(frame.source_slot, frame.index, frame.force_keyframe)
                    .context("Vulkan encode submit failed")?;
            }
            Command::Flush => {
                while context.0.encoded_in_flight() > 0 {
                    collect_frame(&mut context.0, results)?;
                }
            }
        }
    }
    Ok(())
}

fn collect_frame(
    context: &mut VideoContext,
    results: &mpsc::Sender<Result<EncodedFrame>>,
) -> Result<()> {
    let (index, data, source_slot) = context
        .collect_encoded()
        .context("Vulkan encode collect failed")?;
    results
        .send(Ok(EncodedFrame {
            index,
            data,
            source_slot,
        }))
        .context("Vulkan encode receiver closed")
}
