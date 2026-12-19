use crate::render::RenderParams;
use prpr::core::RenderDevice;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Segment {
    pub(super) start: u64,
    pub(super) end: u64,
}
impl Segment {
    pub(super) fn len(self) -> u64 {
        self.end - self.start
    }
}

impl From<std::ops::Range<u64>> for Segment {
    fn from(range: std::ops::Range<u64>) -> Self {
        Self {
            start: range.start,
            end: range.end,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub(super) struct WorkerInit {
    pub(super) params: RenderParams,
    pub(super) dimensions: (u32, u32),
    pub(super) skip: u64,
    pub(super) frames: u64,
    pub(super) device: RenderDevice,
    pub(super) directory: PathBuf,
    pub(super) ffmpeg: String,
    /// The primary needs its scene before reporting Ready. Auxiliary workers
    /// report Ready after their encoder probe and then load the scene while
    /// the parent waits for the primary and begins rendering, so each is
    /// prepared before its first Render request is handled.
    pub(super) preload_scene: bool,
    /// Run the coloured encode/decode probe on every auxiliary device (the
    /// extra adapters are where DPB/image-corruption bugs have shown up); the
    /// primary shares the already-validated single-GPU encoder path and only
    /// pays the preload cost.
    pub(super) run_probe: bool,
}
#[derive(Serialize, Deserialize)]
pub(super) enum Request {
    Render(Segment),
    Stop,
}
#[derive(Serialize, Deserialize)]
pub(super) enum Event {
    Ready {
        device: String,
        probed: bool,
    },
    Progress {
        job: Segment,
        frames: u64,
        seconds: f64,
    },
    Complete {
        job: Segment,
        preparation: f64,
        seconds: f64,
    },
    Failed(String),
}

pub(super) fn emit(event: Event) {
    crate::ipc::client::send(event);
}
pub(super) fn codec_extension(codec: &str) -> &'static str {
    if codec == "hevc" { "h265" } else { "h264" }
}
pub(super) fn segment_path(directory: &Path, job: Segment, codec: &str) -> PathBuf {
    directory.join(format!(
        "{}-{}.{}",
        job.start,
        job.end,
        codec_extension(codec)
    ))
}
