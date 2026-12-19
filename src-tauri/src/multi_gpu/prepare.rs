use super::{
    process::Worker,
    protocol::{Event, WorkerInit},
};
use crate::render::{RenderParams, H264_MAX_EXTENT};
use anyhow::{ensure, Result};
use macroquad::prelude::info;
use prpr::core::render_devices;
use std::sync::mpsc;
pub(crate) struct PreparedRender {
    pub(super) params: RenderParams,
    pub(super) ffmpeg: String,
    pub(super) directory: tempfile::TempDir,
    pub(super) rx: mpsc::Receiver<(usize, Event)>,
    pub(super) workers: Vec<Option<Worker>>,
    /// Adapter names per worker index, kept for the whole run so progress can
    /// keep showing every device even after auxiliary workers are stopped.
    pub(super) device_names: Vec<String>,
    pub(super) total: u64,
}

/// Spawn and preflight one worker per capable adapter. Called before audio
/// mixing so their encode/decode tests overlap the long CPU-side audio encode
/// instead of becoming pure startup latency. Returns `None` when the
/// configuration or hardware does not expose at least two Vulkan
/// H.264-encoding adapters.
pub(crate) fn prepare(
    params: &RenderParams,
    dimensions: (u32, u32),
    skip: u64,
    ffmpeg: &str,
) -> Result<Option<PreparedRender>> {
    let codec = params.config.video_codec.as_str();
    if !params.config.hardware_accel
        || !matches!(codec, "h264" | "hevc")
        || !matches!(params.config.encoder.as_str(), "auto" | "vulkan")
        || std::env::var_os("PHITK_NULL_SINK").is_some()
    {
        info!("Multi-GPU: requires built-in Vulkan H.264/H.265; using the configured single-GPU encoder");
        return Ok(None);
    }
    if codec == "h264" && (dimensions.0 > H264_MAX_EXTENT || dimensions.1 > H264_MAX_EXTENT) {
        return Ok(None);
    }
    ensure!(
        params.config.fps > 0
            && dimensions.0 > 0
            && dimensions.1 > 0
            && dimensions.0 % 2 == 0
            && dimensions.1 % 2 == 0,
        "invalid multi-GPU dimensions/FPS"
    );
    let codec_name = if codec == "hevc" { "H.265" } else { "H.264" };
    let devices = render_devices();
    info!(
        "Multi-GPU: {} Vulkan graphics adapters detected: {:?}",
        devices.len(),
        devices
    );
    let mut encoders: Vec<_> = devices
        .iter()
        .filter(|d| if codec == "hevc" { d.hevc_encode } else { d.h264_encode })
        .cloned()
        .collect();
    if encoders.len() < 2 {
        info!(
            "Multi-GPU: need at least two Vulkan adapters advertising {codec_name} encode, found {}; using single GPU",
            encoders.len()
        );
        return Ok(None);
    }
    // Primary prefers a discrete adapter; every other capable adapter joins
    // as an auxiliary worker (discrete ones first, stable within each kind).
    let primary_at = encoders
        .iter()
        .position(|d| !d.integrated)
        .unwrap_or(0);
    let primary = encoders.remove(primary_at);
    encoders.sort_by_key(|d| d.integrated);
    let selected: Vec<_> = std::iter::once(primary).chain(encoders).collect();
    let device_names: Vec<String> = selected.iter().map(|d| d.name.clone()).collect();
    let directory = tempfile::tempdir()?;
    let (tx, rx) = mpsc::channel();
    let mut workers = Vec::with_capacity(selected.len());
    for (index, device) in selected.into_iter().enumerate() {
        workers.push(Some(Worker::spawn(
            &WorkerInit {
                params: params.clone(),
                dimensions,
                skip,
                // The real total is set before the first Render request. The
                // worker only uses this field to bound its internal job check.
                frames: u64::MAX,
                device,
                directory: directory.path().to_owned(),
                ffmpeg: ffmpeg.to_owned(),
                preload_scene: index == 0,
                run_probe: index != 0,
            },
            index,
            tx.clone(),
        )?));
    }
    // Surface the same encoder facts the single-GPU setup logs, so the log
    // dashboard can describe a multi-GPU run without probing worker logs.
    let qp = crate::render::encoder_qp(&params.config, dimensions.0, dimensions.1);
    info!(
        "Vulkan Video {}: enabled (multi-GPU, {}x{}, qp={})",
        codec_name, dimensions.0, dimensions.1, qp
    );
    if params.config.bitrate_control.eq_ignore_ascii_case("CBR") {
        info!(
            "Vulkan encoder is constant-QP: CBR target '{}' mapped to qp={}",
            params.config.bitrate, qp
        );
    } else {
        info!(
            "Vulkan encoder quality: CRF {} -> qp={}",
            params.config.bitrate, qp
        );
    }
    info!("  Speed preset: (built-in Vulkan Video encoder; the ffmpeg preset is not used)");
    Ok(Some(PreparedRender {
        params: params.clone(),
        ffmpeg: ffmpeg.to_owned(),
        directory,
        rx,
        workers,
        device_names,
        total: 0,
    }))
}

impl PreparedRender {
    pub(crate) fn set_total(&mut self, total: u64) -> bool {
        if total < self.params.config.fps as u64 * 4 {
            return false;
        }
        self.total = total;
        true
    }
}
