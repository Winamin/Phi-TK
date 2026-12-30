use super::{
    process::Worker,
    protocol::{Event, WorkerInit},
    settings::MultiGpuSettings,
};
use crate::{
    multi_gpu_schedule::ScheduleSettings,
    render::{keyframe_interval_frames, RenderParams, H264_MAX_EXTENT},
};
use anyhow::{ensure, Result};
use macroquad::prelude::info;
use prpr::core::{render_devices, RenderDevice};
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
    /// Sanitized schedule settings copied from `params.multi_gpu_settings`.
    pub(super) schedule: ScheduleSettings,
}

#[derive(Debug)]
struct DeviceSelection {
    selected: Vec<RenderDevice>,
    /// True only when `settings.primary_device` was `Some` and matched a
    /// remaining candidate.
    explicit_primary_matched: bool,
}

/// Pure, unit-testable counterpart of the old inline selection, extended with
/// the user device policy. `capable` is the codec-filtered adapter list.
fn select_devices(capable: Vec<RenderDevice>, settings: &MultiGpuSettings) -> DeviceSelection {
    let all = &capable;
    let mut filtered: Vec<RenderDevice> = capable
        .iter()
        .filter(|d| {
            !settings.disabled_devices.iter().any(|r| r.matches(d, all))
                && (settings.include_integrated || !d.integrated)
        })
        .cloned()
        .collect();

    // Defensive dedupe by enumeration index (render_devices() indices are already unique).
    let mut seen = std::collections::HashSet::new();
    filtered.retain(|d| seen.insert(d.index));

    if filtered.is_empty() {
        return DeviceSelection {
            selected: Vec::new(),
            explicit_primary_matched: false,
        };
    }

    // Explicit primary resolved inside the post-policy candidates.
    let explicit = settings
        .primary_device
        .as_ref()
        .and_then(|sel| filtered.iter().position(|d| sel.matches(d, &filtered)));
    let explicit_primary_matched = explicit.is_some();
    let primary_at = explicit
        .or_else(|| filtered.iter().position(|d| !d.integrated))
        .unwrap_or(0);

    let primary = filtered.remove(primary_at);
    filtered.sort_by_key(|d| d.integrated); // stable: discrete first, then enumeration order
    let mut selected = Vec::with_capacity(filtered.len() + 1);
    selected.push(primary);
    selected.extend(filtered);

    if let Some(max) = settings.max_devices {
        selected.truncate((max as usize).max(2));
    }

    DeviceSelection {
        selected,
        explicit_primary_matched,
    }
}

/// Adapter names come from the driver; strip control characters before
/// interpolating them into human-readable log lines so a hostile name cannot
/// split or forge log rows.
fn log_safe(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

/// Global kill switch for the multi-GPU path (step 2 of `prepare`). Kept pure
/// so the gate and its exact log line can be unit-tested without hardware.
fn settings_gate(settings: &MultiGpuSettings) -> Option<&'static str> {
    (!settings.enabled).then_some("Multi-GPU: disabled in Settings; using single GPU")
}

/// Spawn and preflight one worker per capable adapter. Called before audio
/// mixing so their encode/decode tests overlap the long CPU-side audio encode
/// instead of becoming pure startup latency. Returns `None` when the
/// configuration, the global setting, or the device policy does not leave at
/// least two Vulkan H.264/H.265-encoding adapters.
pub(crate) fn prepare(
    params: &RenderParams,
    dimensions: (u32, u32),
    skip: u64,
    ffmpeg: &str,
) -> Result<Option<PreparedRender>> {
    // 1. Existing config gates — unchanged order and exact log strings.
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

    // 2. Global kill switch (effective = preset multiGpu AND settings.enabled).
    let settings = params.multi_gpu_settings.clone().sanitized();
    if let Some(reason) = settings_gate(&settings) {
        info!("{reason}");
        return Ok(None);
    }
    // Keep the sanitized snapshot on PreparedRender / WorkerInit even if a
    // caller handed `prepare` an unsanitized RenderParams.
    let mut sanitized_params = params.clone();
    sanitized_params.multi_gpu_settings = settings.clone();

    // 3. Existing enumeration log, codec filter, raw <2 gate.
    let codec_name = if codec == "hevc" { "H.265" } else { "H.264" };
    let devices = render_devices();
    info!(
        "Multi-GPU: {} Vulkan graphics adapters detected: {:?}",
        devices.len(),
        devices
    );
    let capable: Vec<RenderDevice> = devices
        .iter()
        .filter(|d| {
            if codec == "hevc" {
                d.hevc_encode
            } else {
                d.h264_encode
            }
        })
        .cloned()
        .collect();
    if capable.len() < 2 {
        info!(
            "Multi-GPU: need at least two Vulkan adapters advertising {codec_name} encode, found {}; using single GPU",
            capable.len()
        );
        return Ok(None);
    }
    let capable_count = capable.len();

    // 4-6. Pure device policy: disabled -> integrated -> dedupe -> primary -> order -> cap.
    let selection = select_devices(capable, &settings);
    if selection.selected.len() < 2 {
        info!(
            "Multi-GPU: device selection leaves {} capable adapters; using single GPU",
            selection.selected.len()
        );
        return Ok(None);
    }
    if settings.primary_device.is_some() && !selection.explicit_primary_matched {
        info!("Multi-GPU: preferred primary GPU unavailable; using auto selection");
    }
    let selected = selection.selected;
    let device_count = selected.len();
    let primary_name = log_safe(&selected[0].name);
    let device_names: Vec<String> = selected.iter().map(|d| d.name.clone()).collect();
    info!(
        "Multi-GPU: selected {}/{} capable adapters: {:?}",
        device_count,
        capable_count,
        selected
            .iter()
            .map(|d| format!("#{} {}", d.index, log_safe(&d.name)))
            .collect::<Vec<_>>()
    );

    // 7-8. Worker knobs computed once; probe policy unchanged.
    let keyframe_frames =
        keyframe_interval_frames(params.config.fps, settings.keyframe_interval_seconds);
    let profile = settings.worker_profile;
    let schedule = settings.schedule;
    let directory = tempfile::tempdir()?;
    let (tx, rx) = mpsc::channel();
    let mut workers = Vec::with_capacity(selected.len());
    for (index, device) in selected.into_iter().enumerate() {
        workers.push(Some(Worker::spawn(
            &WorkerInit {
                params: sanitized_params.clone(),
                dimensions,
                skip,
                // The real total is set before the first Render request. The
                // worker only uses this field to bound its internal job check.
                frames: u64::MAX,
                device,
                directory: directory.path().to_owned(),
                ffmpeg: ffmpeg.to_owned(),
                preload_scene: index == 0,
                // No probe toggle: auxiliaries always probe, primary never.
                run_probe: index != 0,
                keyframe_interval_frames: keyframe_frames,
                profile,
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
    info!(
        "Multi-GPU: settings enabled={} devices={} primary={} sample={:.2}s chunks={:.2}/{:.2}s keyframe={}f preflight={}s profile={}",
        settings.enabled,
        device_count,
        primary_name,
        schedule.sample_seconds,
        schedule.primary_chunk_seconds,
        schedule.aux_chunk_seconds,
        keyframe_frames,
        settings.preflight_timeout_seconds,
        settings.worker_profile
    );
    Ok(Some(PreparedRender {
        params: sanitized_params,
        ffmpeg: ffmpeg.to_owned(),
        directory,
        rx,
        workers,
        device_names,
        total: 0,
        schedule,
    }))
}

impl PreparedRender {
    pub(crate) fn set_total(&mut self, total: u64) -> bool {
        let min_seconds = 4.0_f64.max(2.0 * self.schedule.sample_seconds);
        let min_frames = ((self.params.config.fps as f64) * min_seconds).ceil() as u64;
        if total == 0 || total < min_frames {
            info!(
                "Multi-GPU: output too short ({} frames < {}); using single GPU",
                total, min_frames
            );
            return false;
        }
        self.total = total;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::multi_gpu::settings::DeviceRef;

    fn dev(index: usize, vendor: u32, device: u32, name: &str, integrated: bool) -> RenderDevice {
        RenderDevice {
            index,
            name: name.into(),
            vendor_id: vendor,
            device_id: device,
            api_version: 0,
            integrated,
            selected: false,
            h264_encode: true,
            hevc_encode: true,
            av1_encode: false,
        }
    }

    fn dev_ref(index: u32, vendor: u32, device: u32, name: &str) -> DeviceRef {
        DeviceRef {
            index,
            vendor_id: vendor,
            device_id: device,
            name: name.into(),
        }
    }

    fn ids(selection: &DeviceSelection) -> Vec<usize> {
        selection.selected.iter().map(|d| d.index).collect()
    }

    #[test]
    fn select_devices_requires_two_candidates() {
        let empty = select_devices(Vec::new(), &MultiGpuSettings::default());
        assert!(empty.selected.is_empty());
        assert!(!empty.explicit_primary_matched);

        let one = select_devices(
            vec![dev(0, 0x10de, 0x2684, "RTX", false)],
            &MultiGpuSettings::default(),
        );
        assert_eq!(ids(&one), vec![0]);
        assert!(one.selected.len() < 2);
    }

    #[test]
    fn select_devices_default_two_discrete() {
        let capable = vec![
            dev(0, 0x10de, 0x2684, "RTX A", false),
            dev(1, 0x1002, 0x744c, "RX B", false),
        ];
        let selection = select_devices(capable, &MultiGpuSettings::default());
        assert_eq!(ids(&selection), vec![0, 1]);
        assert!(!selection.explicit_primary_matched);
    }

    #[test]
    fn discrete_and_integrated_default() {
        let capable = vec![
            dev(0, 0x8086, 0x46a6, "iGPU", true),
            dev(1, 0x10de, 0x2684, "dGPU", false),
        ];
        let selection = select_devices(capable, &MultiGpuSettings::default());
        assert_eq!(ids(&selection), vec![1, 0]);
        assert!(!selection.explicit_primary_matched);
    }

    #[test]
    fn mixed_devices_order_discrete_first_after_primary() {
        let capable = vec![
            dev(0, 0x8086, 0x46a6, "iGPU 0", true),
            dev(1, 0x10de, 0x2684, "dGPU 1", false),
            dev(2, 0x1002, 0x744c, "dGPU 2", false),
            dev(3, 0x8086, 0x46a7, "iGPU 3", true),
        ];
        let selection = select_devices(capable.clone(), &MultiGpuSettings::default());
        assert_eq!(ids(&selection), vec![1, 2, 0, 3]);

        let five = vec![
            dev(0, 1, 1, "i0", true),
            dev(1, 2, 2, "d1", false),
            dev(2, 3, 3, "d2", false),
            dev(3, 4, 4, "d3", false),
            dev(4, 5, 5, "i4", true),
        ];
        let selection = select_devices(five, &MultiGpuSettings::default());
        assert_eq!(ids(&selection), vec![1, 2, 3, 0, 4]);
    }

    #[test]
    fn disabled_device_excluded_by_exact_ref() {
        let capable = vec![
            dev(0, 0x10de, 0x2684, "RTX A", false),
            dev(1, 0x1002, 0x744c, "RX B", false),
            dev(2, 0x8086, 0x46a6, "iGPU", true),
        ];
        let mut settings = MultiGpuSettings::default();
        settings.disabled_devices = vec![dev_ref(1, 0x1002, 0x744c, "RX B")];
        let selection = select_devices(capable, &settings);
        assert_eq!(ids(&selection), vec![0, 2]);
    }

    #[test]
    fn twin_cards_match_by_index_and_unique_vendor_device_fallback() {
        let twins = || {
            vec![
                dev(0, 0x10de, 0x2684, "RTX", false),
                dev(1, 0x10de, 0x2684, "RTX", false),
                dev(2, 0x1002, 0x744c, "RX", false),
            ]
        };

        let mut settings = MultiGpuSettings::default();
        settings.disabled_devices = vec![dev_ref(0, 0x10de, 0x2684, "renamed")];
        let selection = select_devices(twins(), &settings);
        assert_eq!(ids(&selection), vec![1, 2]);

        // Stale index with twin cards matches neither.
        let mut settings = MultiGpuSettings::default();
        settings.disabled_devices = vec![dev_ref(5, 0x10de, 0x2684, "RTX")];
        let selection = select_devices(twins(), &settings);
        assert_eq!(ids(&selection), vec![0, 1, 2]);

        // Unique vendor+device matches the renumbered card.
        let mut settings = MultiGpuSettings::default();
        settings.disabled_devices = vec![dev_ref(7, 0x1002, 0x744c, "RX")];
        let selection = select_devices(twins(), &settings);
        assert_eq!(ids(&selection), vec![0, 1]);

        // Different vendor/device never matches, even with the same index.
        let mut settings = MultiGpuSettings::default();
        settings.disabled_devices = vec![dev_ref(2, 0x9999, 0x8888, "RX")];
        let selection = select_devices(twins(), &settings);
        assert_eq!(ids(&selection), vec![0, 1, 2]);

        // Renumbered unique card can also be elected explicitly.
        let renumbered = vec![
            dev(3, 0x10de, 0x2684, "RTX", false),
            dev(5, 0x1002, 0x744c, "RX", false),
        ];
        let mut settings = MultiGpuSettings::default();
        settings.primary_device = Some(dev_ref(0, 0x1002, 0x744c, "RX"));
        let selection = select_devices(renumbered, &settings);
        assert_eq!(ids(&selection), vec![5, 3]);
        assert!(selection.explicit_primary_matched);
    }

    #[test]
    fn include_integrated_false_removes_integrated_from_selection_and_primary() {
        let only_integrated = vec![
            dev(0, 0x8086, 0x46a6, "iGPU 0", true),
            dev(1, 0x8086, 0x46a7, "iGPU 1", true),
        ];
        let mut settings = MultiGpuSettings::default();
        settings.include_integrated = false;
        let selection = select_devices(only_integrated, &settings);
        assert!(selection.selected.is_empty());

        let mixed = vec![
            dev(0, 0x8086, 0x46a6, "iGPU", true),
            dev(1, 0x10de, 0x2684, "dGPU 1", false),
            dev(2, 0x1002, 0x744c, "dGPU 2", false),
        ];
        let selection = select_devices(mixed.clone(), &settings);
        assert_eq!(ids(&selection), vec![1, 2]);

        // Integrated explicit primary is removed by the policy and reported unmatched.
        settings.primary_device = Some(dev_ref(0, 0x8086, 0x46a6, "iGPU"));
        let selection = select_devices(mixed, &settings);
        assert_eq!(ids(&selection), vec![1, 2]);
        assert!(!selection.explicit_primary_matched);
    }

    #[test]
    fn explicit_primary_is_moved_to_front_and_rest_ordered() {
        let capable = vec![
            dev(0, 0x10de, 0x2684, "dGPU 0", false),
            dev(1, 0x8086, 0x46a6, "iGPU", true),
            dev(2, 0x1002, 0x744c, "dGPU 2", false),
        ];
        let mut settings = MultiGpuSettings::default();
        settings.primary_device = Some(dev_ref(2, 0x1002, 0x744c, "dGPU 2"));
        let selection = select_devices(capable, &settings);
        assert_eq!(ids(&selection), vec![2, 0, 1]);
        assert!(selection.explicit_primary_matched);
    }

    #[test]
    fn unmatched_disabled_or_excluded_primary_falls_back_to_auto() {
        let capable = || {
            vec![
                dev(0, 0x10de, 0x2684, "dGPU 0", false),
                dev(1, 0x8086, 0x46a6, "iGPU", true),
                dev(2, 0x1002, 0x744c, "dGPU 2", false),
            ]
        };

        // Stale primary.
        let mut settings = MultiGpuSettings::default();
        settings.primary_device = Some(dev_ref(9, 0x1234, 0x5678, "ghost"));
        let selection = select_devices(capable(), &settings);
        assert_eq!(ids(&selection), vec![0, 2, 1]);
        assert!(!selection.explicit_primary_matched);

        // Disabled primary.
        let mut settings = MultiGpuSettings::default();
        settings.primary_device = Some(dev_ref(0, 0x10de, 0x2684, "dGPU 0"));
        settings.disabled_devices = vec![dev_ref(0, 0x10de, 0x2684, "dGPU 0")];
        let selection = select_devices(capable(), &settings);
        assert_eq!(ids(&selection), vec![2, 1]);
        assert!(!selection.explicit_primary_matched);
    }

    #[test]
    fn max_devices_truncates_after_primary_election() {
        let capable = || {
            vec![
                dev(0, 0x10de, 0x2684, "dGPU 0", false),
                dev(1, 0x10de, 0x2685, "dGPU 1", false),
                dev(2, 0x1002, 0x744c, "dGPU 2", false),
            ]
        };

        let mut settings = MultiGpuSettings::default();
        settings.max_devices = Some(2);
        let selection = select_devices(capable(), &settings);
        assert_eq!(ids(&selection), vec![0, 1]);

        settings.primary_device = Some(dev_ref(2, 0x1002, 0x744c, "dGPU 2"));
        let selection = select_devices(capable(), &settings);
        assert_eq!(ids(&selection), vec![2, 0]);

        settings.max_devices = None;
        let selection = select_devices(capable(), &settings);
        assert_eq!(ids(&selection), vec![2, 0, 1]);

        settings.max_devices = Some(1);
        let selection = select_devices(capable(), &settings);
        assert_eq!(ids(&selection), vec![2, 0]);
    }

    #[test]
    fn duplicate_enumeration_indices_are_deduped() {
        let capable = vec![
            dev(0, 0x10de, 0x2684, "dGPU 0", false),
            dev(0, 0x10de, 0x2684, "dGPU 0", false),
            dev(1, 0x1002, 0x744c, "dGPU 1", false),
        ];
        let selection = select_devices(capable, &MultiGpuSettings::default());
        assert_eq!(ids(&selection), vec![0, 1]);
        assert_eq!(selection.selected.len(), 2);
    }

    #[test]
    fn device_matching_uses_capable_universe_for_filter_and_remaining_for_primary() {
        let twins = vec![
            dev(0, 0x10de, 0x2684, "RTX", false),
            dev(1, 0x10de, 0x2684, "RTX", false),
            dev(2, 0x8086, 0x46a6, "iGPU", true),
        ];

        // Twin primary with a stale index: two twins remain, so the stale ref matches neither.
        let mut settings = MultiGpuSettings::default();
        settings.primary_device = Some(dev_ref(4, 0x10de, 0x2684, "RTX"));
        let selection = select_devices(twins.clone(), &settings);
        assert_eq!(ids(&selection), vec![0, 1, 2]);
        assert!(!selection.explicit_primary_matched);

        // Disabling one twin leaves the other unique in the post-policy
        // universe, so a stale-index primary ref matches it explicitly.
        settings.disabled_devices = vec![dev_ref(0, 0x10de, 0x2684, "RTX")];
        settings.primary_device = Some(dev_ref(9, 0x10de, 0x2684, "RTX"));
        let selection = select_devices(twins.clone(), &settings);
        assert_eq!(ids(&selection), vec![1, 2]);
        assert!(selection.explicit_primary_matched);

        // Filter matching uses the pre-policy universe: with both twins present,
        // a stale-index ref still matches neither when the other is disabled.
        let mut settings = MultiGpuSettings::default();
        settings.disabled_devices = vec![
            dev_ref(0, 0x10de, 0x2684, "RTX"),
            dev_ref(9, 0x10de, 0x2684, "RTX"),
        ];
        let selection = select_devices(twins.clone(), &settings);
        assert_eq!(ids(&selection), vec![1, 2]);

        // With the integrated adapter excluded, the explicit integrated primary
        // cannot match anything in the remaining set.
        let mut settings = MultiGpuSettings::default();
        settings.include_integrated = false;
        settings.primary_device = Some(dev_ref(2, 0x8086, 0x46a6, "iGPU"));
        let selection = select_devices(twins, &settings);
        assert_eq!(ids(&selection), vec![0, 1]);
        assert!(!selection.explicit_primary_matched);
    }

    #[test]
    fn settings_gate_rejects_only_disabled_settings() {
        let defaults = MultiGpuSettings::default();
        assert_eq!(settings_gate(&defaults), None);

        let mut disabled = MultiGpuSettings::default();
        disabled.enabled = false;
        assert_eq!(
            settings_gate(&disabled),
            Some("Multi-GPU: disabled in Settings; using single GPU")
        );
    }

    #[test]
    fn log_safe_strips_control_characters() {
        assert_eq!(
            log_safe("NVIDIA GeForce RTX 4090"),
            "NVIDIA GeForce RTX 4090"
        );
        assert_eq!(
            log_safe("RTX\nMulti-GPU: forged\r\x1b[31m"),
            "RTX Multi-GPU: forged  [31m"
        );
        assert_eq!(log_safe(""), "");
    }

    fn prepared_for_total(fps: u32, sample_seconds: f64) -> PreparedRender {
        let mut config = crate::render::RenderConfig::default();
        config.fps = fps;
        let (_tx, rx) = mpsc::channel::<(usize, Event)>();
        PreparedRender {
            params: RenderParams {
                path: std::path::PathBuf::default(),
                info: prpr::info::ChartInfo::default(),
                config,
                multi_gpu_settings: MultiGpuSettings::default(),
            },
            ffmpeg: String::new(),
            directory: tempfile::tempdir().unwrap(),
            rx,
            workers: Vec::new(),
            device_names: Vec::new(),
            total: 0,
            schedule: ScheduleSettings {
                sample_seconds,
                ..Default::default()
            },
        }
    }

    #[test]
    fn set_total_uses_sample_derived_minimum_and_rejects_zero() {
        // Default 2.0 s sample: min = ceil(fps * max(4.0, 2 * 2.0)) = 240 at 60 fps.
        let mut render = prepared_for_total(60, 2.0);
        assert!(!render.set_total(0));
        assert_eq!(render.total, 0);
        assert!(!render.set_total(239));
        assert_eq!(render.total, 0);
        assert!(render.set_total(240));
        assert_eq!(render.total, 240);
        assert!(render.set_total(241));
        assert_eq!(render.total, 241);

        // Longer sample: min = ceil(60 * max(4.0, 2 * 5.0)) = 600.
        let mut render = prepared_for_total(60, 5.0);
        assert!(!render.set_total(599));
        assert_eq!(render.total, 0);
        assert!(render.set_total(600));
        assert_eq!(render.total, 600);

        // Shorter sample never drops below the 4 s floor: ceil(30 * 4.0) = 120.
        let mut render = prepared_for_total(30, 1.0);
        assert!(!render.set_total(119));
        assert_eq!(render.total, 0);
        assert!(render.set_total(120));
        assert_eq!(render.total, 120);
    }
}
