use super::{
    process::Worker,
    protocol::{Event, WorkerInit},
};
use crate::render::RenderParams;
use anyhow::{ensure, Result};
use macroquad::prelude::info;
use prpr::core::render_devices;
use std::sync::mpsc;
pub(crate) struct PreparedRender {
    pub(super) params: RenderParams,
    pub(super) ffmpeg: String,
    pub(super) directory: tempfile::TempDir,
    pub(super) rx: mpsc::Receiver<(usize, Event)>,
    pub(super) workers: [Option<Worker>; 2],
    /// Adapter names for the primary and helper, kept for the whole run so
    /// progress can keep showing both devices after the helper is stopped.
    pub(super) device_names: [String; 2],
    pub(super) total: u64,
}

/// Spawn and preflight both GPU workers. Called before audio mixing so their
/// encode/decode tests overlap the long CPU-side audio encode instead of
/// becoming pure startup latency. Returns `None` when the configuration or
/// hardware does not support an NVIDIA + AMD iGPU H.264 pair.
pub(crate) fn prepare(
    params: &RenderParams,
    dimensions: (u32, u32),
    skip: u64,
    ffmpeg: &str,
) -> Result<Option<PreparedRender>> {
    if !params.config.hardware_accel
        || params.config.video_codec != "h264"
        || !matches!(params.config.encoder.as_str(), "auto" | "vulkan")
        || std::env::var_os("PHITK_NULL_SINK").is_some()
    {
        info!("Multi-GPU: requires built-in Vulkan H.264; using the configured single-GPU encoder");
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
    let devices = render_devices();
    info!(
        "Multi-GPU: {} Vulkan graphics adapters detected: {:?}",
        devices.len(),
        devices
    );
    let primary = devices
        .iter()
        .find(|d| d.vendor_id == 0x10de && d.h264_encode);
    let helper = devices
        .iter()
        .find(|d| d.vendor_id == 0x1002 && d.integrated && d.h264_encode);
    let (Some(primary), Some(helper)) = (primary, helper) else {
        info!("Multi-GPU: no NVIDIA + AMD iGPU pair advertising H.264 encode; using single GPU");
        return Ok(None);
    };
    let device_names = [primary.name.clone(), helper.name.clone()];
    let directory = tempfile::tempdir()?;
    let (tx, rx) = mpsc::channel();
    let mut workers: [Option<Worker>; 2] = [None, None];
    for (index, device) in [primary, helper].into_iter().enumerate() {
        workers[index] = Some(Worker::spawn(
            &WorkerInit {
                params: params.clone(),
                dimensions,
                skip,
                // The real total is set before the first Render request. The
                // worker only uses this field to bound its internal job check.
                frames: u64::MAX,
                device: device.clone(),
                directory: directory.path().to_owned(),
                ffmpeg: ffmpeg.to_owned(),
                preload_scene: index == 0,
                run_probe: index == 1,
            },
            index,
            tx.clone(),
        )?);
    }
    // Surface the same encoder facts the single-GPU setup logs, so the log
    // dashboard can describe a multi-GPU run without probing worker logs.
    let qp = crate::render::encoder_qp(&params.config, dimensions.0, dimensions.1);
    info!(
        "Vulkan Video H.264: enabled (multi-GPU, {}x{}, qp={})",
        dimensions.0, dimensions.1, qp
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
