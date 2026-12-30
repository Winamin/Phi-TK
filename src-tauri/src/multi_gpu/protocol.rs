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
    /// Effective GOP length in frames, computed once by `prepare()`; 0 (old JSON /
    /// default) makes the worker fall back to `fps * 2`.
    #[serde(default)]
    pub(super) keyframe_interval_frames: u64,
    /// Worker profiling switch from Settings; ORed with `PHITK_WORKER_PROFILE`.
    #[serde(default)]
    pub(super) profile: bool,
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
    if codec == "hevc" {
        "h265"
    } else {
        "h264"
    }
}
pub(super) fn segment_path(directory: &Path, job: Segment, codec: &str) -> PathBuf {
    directory.join(format!(
        "{}-{}.{}",
        job.start,
        job.end,
        codec_extension(codec)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::RenderConfig;
    use prpr::info::ChartInfo;

    fn sample_init() -> WorkerInit {
        WorkerInit {
            params: RenderParams {
                path: PathBuf::from("chart.json"),
                info: ChartInfo::default(),
                config: RenderConfig::default(),
                multi_gpu_settings: Default::default(),
            },
            dimensions: (1280, 720),
            skip: 0,
            frames: 120,
            device: RenderDevice {
                index: 1,
                name: "Test GPU".to_owned(),
                vendor_id: 0x10de,
                device_id: 0x2684,
                api_version: 0,
                integrated: false,
                selected: false,
                h264_encode: true,
                hevc_encode: true,
                av1_encode: false,
            },
            directory: PathBuf::from("segments"),
            ffmpeg: "ffmpeg".to_owned(),
            preload_scene: false,
            run_probe: true,
            keyframe_interval_frames: 180,
            profile: true,
        }
    }

    #[test]
    fn worker_init_round_trips_settings_fields() {
        let encoded = serde_json::to_string(&sample_init()).unwrap();
        let decoded: WorkerInit = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded.keyframe_interval_frames, 180);
        assert!(decoded.profile);
        assert_eq!(decoded.dimensions, (1280, 720));
        assert!(decoded.run_probe);
    }

    #[test]
    fn worker_init_defaults_settings_fields_for_old_payloads() {
        let mut value = serde_json::to_value(sample_init()).unwrap();
        let object = value.as_object_mut().unwrap();
        assert!(object.remove("keyframe_interval_frames").is_some());
        assert!(object.remove("profile").is_some());
        let decoded: WorkerInit = serde_json::from_value(value).unwrap();
        assert_eq!(decoded.keyframe_interval_frames, 0);
        assert!(!decoded.profile);
        // Pre-existing fields still decode unchanged.
        assert_eq!(decoded.frames, 120);
        assert!(decoded.run_probe);
    }
}
