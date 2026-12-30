//! Machine-scoped multi-GPU settings persisted in `CONFIG_DIR/multi_gpu.json`.
use super::coordinator::PREFLIGHT_TIMEOUT;
use crate::multi_gpu_schedule::ScheduleSettings;
use anyhow::{bail, Context, Result};
use macroquad::prelude::warn;
use prpr::core::RenderDevice;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    io::Write,
    path::{Path, PathBuf},
};

pub(crate) const MULTI_GPU_SETTINGS_FILE: &str = "multi_gpu.json";
pub(crate) const MULTI_GPU_SETTINGS_VERSION: u32 = 1;
pub(crate) const DEFAULT_KEYFRAME_INTERVAL_SECONDS: f64 = 2.0;
pub(crate) const MAX_DISABLED_DEVICES: usize = 32;
/// Hard cap on `multi_gpu.json` size. Anything larger is treated as corrupt
/// instead of being read into memory (hand-edited files are a few hundred bytes).
const MAX_SETTINGS_FILE_BYTES: u64 = 256 * 1024;
/// Longest `DeviceRef.name` kept by `sanitized()` (display/diagnostic only).
const MAX_DEVICE_NAME_CHARS: usize = 256;

const KEYFRAME_MIN_SECONDS: f64 = 1.0;
const KEYFRAME_MAX_SECONDS: f64 = 10.0;
const PREFLIGHT_MIN_SECONDS: u32 = 10;
const PREFLIGHT_MAX_SECONDS: u32 = 600;
const MAX_DEVICES_MIN: u32 = 2;
const MAX_DEVICES_MAX: u32 = 16;

/// Canonical top-level keys; whole-object IPC writes must carry all of them.
const SETTINGS_TOP_LEVEL_KEYS: [&str; 10] = [
    "version",
    "enabled",
    "disabledDevices",
    "primaryDevice",
    "includeIntegrated",
    "maxDevices",
    "schedule",
    "keyframeIntervalSeconds",
    "preflightTimeoutSeconds",
    "workerProfile",
];
const SCHEDULE_KEYS: [&str; 3] = ["sampleSeconds", "primaryChunkSeconds", "auxChunkSeconds"];

/// Stable host identity for a physical adapter. `vendor_id` + `device_id` is the
/// primary key; `index` (Vulkan enumeration position = `MINIQUAD_VULKAN_DEVICE_INDEX`)
/// disambiguates twin cards and is treated as a hint when drivers renumber.
/// `name` is display/diagnostic only and is never used for matching.
///
/// The numeric keys are required whenever a ref object is present (serde's struct
/// visitor would otherwise accept `{}` or positional arrays); only `name` defaults.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DeviceRef {
    pub index: u32,
    pub vendor_id: u32,
    pub device_id: u32,
    #[serde(default)]
    pub name: String,
}

impl DeviceRef {
    #[allow(dead_code)] // spec-mandated helper; the frontend builds refs from the probe, tests exercise it
    pub(crate) fn from_device(d: &RenderDevice) -> Self {
        Self {
            index: u32::try_from(d.index).unwrap_or(u32::MAX),
            vendor_id: d.vendor_id,
            device_id: d.device_id,
            name: d.name.clone(),
        }
    }

    /// vendor+device must match; the stored index must equal the live index, or
    /// (driver renumbered adapters) the vendor+device pair must be unique in `all`.
    pub(crate) fn matches(&self, d: &RenderDevice, all: &[RenderDevice]) -> bool {
        if d.vendor_id != self.vendor_id || d.device_id != self.device_id {
            return false;
        }
        if d.index == self.index as usize {
            return true;
        }
        all.iter()
            .filter(|o| o.vendor_id == self.vendor_id && o.device_id == self.device_id)
            .count()
            == 1
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(crate) struct MultiGpuSettings {
    pub version: u32,
    pub enabled: bool,
    pub disabled_devices: Vec<DeviceRef>,
    pub primary_device: Option<DeviceRef>,
    pub include_integrated: bool,
    pub max_devices: Option<u32>,
    pub schedule: ScheduleSettings,
    pub keyframe_interval_seconds: f64,
    pub preflight_timeout_seconds: u32,
    pub worker_profile: bool,
}

impl Default for MultiGpuSettings {
    fn default() -> Self {
        Self {
            version: MULTI_GPU_SETTINGS_VERSION,
            enabled: true,
            disabled_devices: Vec::new(),
            primary_device: None,
            include_integrated: true,
            max_devices: None,
            schedule: ScheduleSettings::default(),
            keyframe_interval_seconds: DEFAULT_KEYFRAME_INTERVAL_SECONDS,
            preflight_timeout_seconds: PREFLIGHT_TIMEOUT.as_secs() as u32,
            worker_profile: false,
        }
    }
}

impl MultiGpuSettings {
    /// Clamp/normalize every field. Idempotent; `Default` is a fixed point.
    pub(crate) fn sanitized(mut self) -> Self {
        self.version = MULTI_GPU_SETTINGS_VERSION;
        self.disabled_devices = dedupe_device_refs(std::mem::take(&mut self.disabled_devices))
            .into_iter()
            .map(sanitize_device_ref)
            .collect();
        self.primary_device = self.primary_device.take().map(sanitize_device_ref);
        self.max_devices = self
            .max_devices
            .map(|n| n.clamp(MAX_DEVICES_MIN, MAX_DEVICES_MAX));
        self.schedule = self.schedule.sanitized();
        self.keyframe_interval_seconds = if self.keyframe_interval_seconds.is_finite() {
            self.keyframe_interval_seconds
                .clamp(KEYFRAME_MIN_SECONDS, KEYFRAME_MAX_SECONDS)
                .round()
        } else {
            DEFAULT_KEYFRAME_INTERVAL_SECONDS
        };
        self.preflight_timeout_seconds = self
            .preflight_timeout_seconds
            .clamp(PREFLIGHT_MIN_SECONDS, PREFLIGHT_MAX_SECONDS);
        self
    }
}

/// `name` is only ever displayed (banner, saved-kept lines); strip control
/// characters and bound its length so a hand-edited or IPC-supplied name cannot
/// inject log/newline noise or bloat the UI. Idempotent.
fn sanitize_device_ref(mut r: DeviceRef) -> DeviceRef {
    r.name = r
        .name
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_DEVICE_NAME_CHARS)
        .collect();
    r
}

/// Shape-check and deserialize a raw settings JSON value (file or IPC payload).
///
/// serde's derived struct visitors also accept JSON arrays (positionally, or as
/// defaults via `#[serde(default)]`), so wrong nested shapes are rejected up
/// front: the root, `schedule`, `primaryDevice` and every `disabledDevices`
/// entry must be objects (`primaryDevice` may also be `null`). `require_all`
/// additionally demands every canonical key, used for whole-object IPC writes
/// so a partial payload cannot silently reset the other fields to defaults.
pub(crate) fn parse_settings_json(
    value: serde_json::Value,
    require_all: bool,
) -> Result<MultiGpuSettings> {
    let Some(obj) = value.as_object() else {
        bail!("expected a JSON object");
    };
    if require_all {
        for key in SETTINGS_TOP_LEVEL_KEYS {
            if !obj.contains_key(key) {
                bail!("missing required key \"{key}\"");
            }
        }
    }
    if let Some(schedule) = obj.get("schedule") {
        let Some(schedule) = schedule.as_object() else {
            bail!("\"schedule\" must be an object");
        };
        if require_all {
            for key in SCHEDULE_KEYS {
                if !schedule.contains_key(key) {
                    bail!("missing required key \"schedule.{key}\"");
                }
            }
        }
    }
    if let Some(primary) = obj.get("primaryDevice") {
        if !primary.is_null() && !primary.is_object() {
            bail!("\"primaryDevice\" must be an object or null");
        }
    }
    if let Some(disabled) = obj.get("disabledDevices") {
        let Some(entries) = disabled.as_array() else {
            bail!("\"disabledDevices\" must be an array");
        };
        if entries.iter().any(|entry| !entry.is_object()) {
            bail!("every \"disabledDevices\" entry must be an object");
        }
    }
    // Missing keys fall back to `Default` (lenient partial files); wrong field
    // types and missing `DeviceRef` numeric keys fail here.
    let settings: MultiGpuSettings = serde_json::from_value(value)?;
    Ok(settings)
}

fn dedupe_device_refs(refs: Vec<DeviceRef>) -> Vec<DeviceRef> {
    let mut seen = HashSet::new();
    let mut out = Vec::with_capacity(refs.len().min(MAX_DISABLED_DEVICES));
    for r in refs {
        if out.len() >= MAX_DISABLED_DEVICES {
            break;
        }
        if seen.insert((r.index, r.vendor_id, r.device_id)) {
            out.push(r);
        }
    }
    out
}

fn settings_path(dir: &Path) -> PathBuf {
    dir.join(MULTI_GPU_SETTINGS_FILE)
}

/// Missing file -> defaults without creating the file. Existing non-file, read
/// failure, oversize, or parse/shape failure -> `Err`. The returned value is
/// always sanitized.
pub(crate) fn load_from_dir(dir: &Path) -> Result<MultiGpuSettings> {
    let path = settings_path(dir);
    let metadata = match std::fs::metadata(&path) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(MultiGpuSettings::default());
        }
        Err(error) => {
            return Err(error).with_context(|| format!("failed to inspect {}", path.display()));
        }
    };
    if !metadata.is_file() {
        bail!("{} is not a file", path.display());
    }
    if metadata.len() > MAX_SETTINGS_FILE_BYTES {
        bail!(
            "failed to parse {}: file is too large ({} bytes, limit {} bytes)",
            path.display(),
            metadata.len(),
            MAX_SETTINGS_FILE_BYTES
        );
    }
    let bytes =
        std::fs::read(&path).with_context(|| format!("failed to read {}", path.display()))?;
    // Files saved by Windows PowerShell 5.1 / old Notepad may start with a UTF-8 BOM,
    // which `serde_json::from_slice` does not skip.
    const UTF8_BOM: &[u8] = &[0xEF, 0xBB, 0xBF];
    let bytes = bytes.as_slice();
    let bytes = bytes.strip_prefix(UTF8_BOM).unwrap_or(bytes);
    let value: serde_json::Value = serde_json::from_slice(bytes)
        .with_context(|| format!("failed to parse {}", path.display()))?;
    let settings = parse_settings_json(value, false)
        .with_context(|| format!("failed to parse {}", path.display()))?;
    if settings.version != MULTI_GPU_SETTINGS_VERSION {
        warn!(
            "Multi-GPU settings version {} in {} is not {}; parsing leniently",
            settings.version,
            path.display(),
            MULTI_GPU_SETTINGS_VERSION
        );
    }
    Ok(settings.sanitized())
}

/// Sanitize, write pretty JSON atomically (temp file in `dir` -> write -> sync
/// -> persist), and return the effective settings actually persisted.
pub(crate) fn save_to_dir(dir: &Path, settings: &MultiGpuSettings) -> Result<MultiGpuSettings> {
    std::fs::create_dir_all(dir)
        .with_context(|| format!("failed to create config directory {}", dir.display()))?;
    let path = settings_path(dir);
    if path.exists() && !path.is_file() {
        bail!("{} is not a file", path.display());
    }
    let effective = settings.clone().sanitized();
    let bytes = serde_json::to_vec_pretty(&effective).context("failed to serialize settings")?;
    let mut temp = tempfile::NamedTempFile::new_in(dir)
        .with_context(|| format!("failed to create a temporary file in {}", dir.display()))?;
    temp.write_all(&bytes)
        .with_context(|| format!("failed to write {}", path.display()))?;
    temp.as_file()
        .sync_all()
        .with_context(|| format!("failed to sync {}", path.display()))?;
    temp.persist(&path)
        .map_err(|error| error.error)
        .with_context(|| format!("failed to replace {}", path.display()))?;
    Ok(effective)
}

pub(crate) fn load_for_config_dir() -> Result<MultiGpuSettings> {
    let dir = crate::common::CONFIG_DIR
        .get()
        .context("config directory is not initialized")?;
    load_from_dir(dir)
}

pub(crate) fn save_for_config_dir(settings: &MultiGpuSettings) -> Result<MultiGpuSettings> {
    let dir = crate::common::CONFIG_DIR
        .get()
        .context("config directory is not initialized")?;
    save_to_dir(dir, settings)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn dev(index: usize, vendor_id: u32, device_id: u32, name: &str) -> RenderDevice {
        RenderDevice {
            index,
            name: name.into(),
            vendor_id,
            device_id,
            api_version: 0,
            integrated: false,
            selected: false,
            h264_encode: true,
            hevc_encode: true,
            av1_encode: false,
        }
    }

    fn reference(vendor_id: u32, device_id: u32, index: u32, name: &str) -> DeviceRef {
        DeviceRef {
            index,
            vendor_id,
            device_id,
            name: name.into(),
        }
    }

    #[test]
    fn defaults_match_current_behavior() {
        let d = MultiGpuSettings::default();
        assert_eq!(d.version, 1);
        assert!(d.enabled);
        assert!(d.disabled_devices.is_empty());
        assert_eq!(d.primary_device, None);
        assert!(d.include_integrated);
        assert_eq!(d.max_devices, None);
        assert_eq!(d.schedule.sample_seconds, 2.0);
        assert_eq!(d.schedule.primary_chunk_seconds, 2.5);
        assert_eq!(d.schedule.aux_chunk_seconds, 2.0);
        assert_eq!(d.keyframe_interval_seconds, 2.0);
        assert_eq!(d.preflight_timeout_seconds, 60);
        assert!(!d.worker_profile);
    }

    #[test]
    fn missing_file_returns_defaults_without_creating_file() {
        let dir = tempfile::tempdir().unwrap();
        let loaded = load_from_dir(dir.path()).unwrap();
        assert_eq!(loaded, MultiGpuSettings::default());
        assert!(!dir.path().join(MULTI_GPU_SETTINGS_FILE).exists());
    }

    #[test]
    fn corrupt_or_non_file_returns_error() {
        for content in [
            "{bad",
            "null",
            "[]",
            r#"{"maxDevices":"2"}"#,
            r#"{"preflightTimeoutSeconds":-1}"#,
            // Nested wrong shapes: serde's derived struct visitors would otherwise
            // accept arrays positionally or as defaults.
            r#"{"schedule":[]}"#,
            r#"{"schedule":[3]}"#,
            r#"{"schedule":null}"#,
            r#"{"primaryDevice":[]}"#,
            r#"{"primaryDevice":[0,0,0,"x"]}"#,
            r#"{"primaryDevice":{}}"#,
            r#"{"primaryDevice":{"index":0,"vendorId":1}}"#,
            r#"{"disabledDevices":{}}"#,
            r#"{"disabledDevices":null}"#,
            r#"{"disabledDevices":[{}]}"#,
            r#"{"disabledDevices":[[0,4110,8708,"x"]]}"#,
            r#"{"disabledDevices":[{"index":0,"vendorId":1}]}"#,
        ] {
            let dir = tempfile::tempdir().unwrap();
            fs::write(dir.path().join(MULTI_GPU_SETTINGS_FILE), content).unwrap();
            assert!(
                load_from_dir(dir.path()).is_err(),
                "expected error for {content}"
            );
        }

        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join(MULTI_GPU_SETTINGS_FILE)).unwrap();
        assert!(load_from_dir(dir.path()).is_err());
        // Saving over a non-file target is rejected instead of replacing it.
        assert!(save_to_dir(dir.path(), &MultiGpuSettings::default()).is_err());
    }

    #[test]
    fn bom_prefixed_file_parses() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(MULTI_GPU_SETTINGS_FILE),
            b"\xEF\xBB\xBF{\"enabled\":false}",
        )
        .unwrap();
        let loaded = load_from_dir(dir.path()).unwrap();
        assert!(!loaded.enabled);
    }

    #[test]
    fn oversized_file_is_rejected_without_parsing() {
        let dir = tempfile::tempdir().unwrap();
        let content = vec![b' '; MAX_SETTINGS_FILE_BYTES as usize + 1];
        fs::write(dir.path().join(MULTI_GPU_SETTINGS_FILE), content).unwrap();
        let error = load_from_dir(dir.path()).unwrap_err();
        assert!(format!("{error:#}").contains("too large"), "{error:#}");
    }

    #[test]
    fn device_ref_requires_numeric_keys_but_name_defaults() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(MULTI_GPU_SETTINGS_FILE),
            r#"{"primaryDevice":{"index":4,"vendorId":4098,"deviceId":29695},"disabledDevices":[{"index":0,"vendorId":4318,"deviceId":8708,"name":"RTX"}]}"#,
        )
        .unwrap();
        let loaded = load_from_dir(dir.path()).unwrap();
        assert_eq!(loaded.primary_device, Some(reference(4098, 29695, 4, "")));
        assert_eq!(
            loaded.disabled_devices,
            vec![reference(4318, 8708, 0, "RTX")]
        );
    }

    #[test]
    fn load_sanitizes_persisted_values() {
        // O3: 301-600 loads as-is; anything outside the hard clamps is clamped.
        for (content, expected) in [
            (r#"{"preflightTimeoutSeconds":301}"#, 301),
            (r#"{"preflightTimeoutSeconds":999}"#, 600),
            (r#"{"preflightTimeoutSeconds":0}"#, 10),
        ] {
            let dir = tempfile::tempdir().unwrap();
            fs::write(dir.path().join(MULTI_GPU_SETTINGS_FILE), content).unwrap();
            let loaded = load_from_dir(dir.path()).unwrap();
            assert_eq!(loaded.preflight_timeout_seconds, expected, "{content}");
        }

        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(MULTI_GPU_SETTINGS_FILE),
            r#"{
                "version": 2,
                "maxDevices": 99,
                "keyframeIntervalSeconds": 99,
                "schedule": {"sampleSeconds": 0.01, "primaryChunkSeconds": 100, "auxChunkSeconds": 0.1},
                "disabledDevices": [{"index": 0, "vendorId": 1, "deviceId": 2, "name": "line\nbreak\u001b[31m"}]
            }"#,
        )
        .unwrap();
        let loaded = load_from_dir(dir.path()).unwrap();
        assert_eq!(loaded.version, 1);
        assert_eq!(loaded.max_devices, Some(16));
        assert_eq!(loaded.keyframe_interval_seconds, 10.0);
        assert_eq!(loaded.schedule.sample_seconds, 0.25);
        assert_eq!(loaded.schedule.primary_chunk_seconds, 10.0);
        assert_eq!(loaded.schedule.aux_chunk_seconds, 0.5);
        assert_eq!(loaded.disabled_devices[0].name, "linebreak[31m");
        assert_eq!(loaded.clone().sanitized(), loaded);
    }

    #[test]
    fn device_name_is_stripped_and_truncated() {
        let long = format!("{}\u{7}", "显卡".repeat(300));
        let settings = MultiGpuSettings {
            disabled_devices: vec![DeviceRef {
                name: long.clone(),
                ..reference(1, 2, 0, "")
            }],
            primary_device: Some(DeviceRef {
                name: long,
                ..reference(1, 2, 1, "")
            }),
            ..Default::default()
        }
        .sanitized();
        let expected: String = "显卡".repeat(MAX_DEVICE_NAME_CHARS / 2);
        assert_eq!(expected.chars().count(), MAX_DEVICE_NAME_CHARS);
        assert_eq!(settings.disabled_devices[0].name, expected);
        assert_eq!(settings.primary_device.as_ref().unwrap().name, expected);
        assert_eq!(settings.clone().sanitized(), settings);
    }

    #[test]
    fn save_sanitizes_and_writes_to_created_directory() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("nested/config");
        let raw = MultiGpuSettings {
            version: 7,
            max_devices: Some(99),
            preflight_timeout_seconds: 0,
            keyframe_interval_seconds: 99.0,
            ..Default::default()
        };
        let effective = save_to_dir(&dir, &raw).unwrap();
        assert_eq!(effective.version, 1);
        assert_eq!(effective.max_devices, Some(16));
        assert_eq!(effective.preflight_timeout_seconds, 10);
        assert_eq!(effective.keyframe_interval_seconds, 10.0);

        let text = fs::read_to_string(dir.join(MULTI_GPU_SETTINGS_FILE)).unwrap();
        let on_disk: MultiGpuSettings = serde_json::from_str(&text).unwrap();
        assert_eq!(on_disk, effective);
        assert_eq!(load_from_dir(&dir).unwrap(), effective);
        // No temporary files are left behind.
        assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);

        // Overwriting through the temp file replaces the content and leaves one file.
        let mut changed = effective.clone();
        changed.worker_profile = true;
        let second = save_to_dir(&dir, &changed).unwrap();
        assert!(second.worker_profile);
        assert_eq!(load_from_dir(&dir).unwrap(), second);
        let entries: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(
            entries,
            vec![std::ffi::OsString::from(MULTI_GPU_SETTINGS_FILE)]
        );
    }

    #[test]
    fn ipc_payload_requires_full_canonical_object() {
        let full = serde_json::to_value(MultiGpuSettings::default()).unwrap();
        assert_eq!(
            parse_settings_json(full.clone(), true).unwrap(),
            MultiGpuSettings::default()
        );

        for missing in SETTINGS_TOP_LEVEL_KEYS {
            let mut value = full.clone();
            value.as_object_mut().unwrap().remove(missing);
            assert!(
                parse_settings_json(value, true).is_err(),
                "expected error when {missing} is missing"
            );
        }
        for missing in SCHEDULE_KEYS {
            let mut value = full.clone();
            value["schedule"].as_object_mut().unwrap().remove(missing);
            assert!(
                parse_settings_json(value, true).is_err(),
                "expected error when schedule.{missing} is missing"
            );
        }

        for value in [
            serde_json::json!([]),
            serde_json::json!({}),
            serde_json::json!({"enabled": false}),
        ] {
            assert!(parse_settings_json(value.clone(), true).is_err());
        }
        // Lenient (file) mode still accepts partial objects; non-object roots never.
        assert!(parse_settings_json(serde_json::json!([]), false).is_err());
        assert_eq!(
            parse_settings_json(serde_json::json!({}), false)
                .unwrap()
                .sanitized(),
            MultiGpuSettings::default()
        );
        let partial = parse_settings_json(serde_json::json!({"enabled": false}), false).unwrap();
        assert!(!partial.enabled);

        for bad in [
            serde_json::json!({"schedule": []}),
            serde_json::json!({"primaryDevice": []}),
            serde_json::json!({"disabledDevices": [{}]}),
            serde_json::json!({"disabledDevices": [[0, 1, 2, "x"]]}),
        ] {
            assert!(parse_settings_json(bad.clone(), false).is_err());
            assert!(parse_settings_json(bad, true).is_err());
        }
    }

    #[test]
    fn round_trip_pretty_camel_case() {
        let dir = tempfile::tempdir().unwrap();
        let mut settings = MultiGpuSettings::default();
        settings.enabled = false;
        settings.disabled_devices = vec![reference(0x10de, 0x2204, 1, "Twin B")];
        settings.primary_device = Some(reference(0x1002, 0x73bf, 2, "Radeon"));
        settings.include_integrated = false;
        settings.max_devices = Some(4);
        settings.schedule = ScheduleSettings {
            sample_seconds: 3.0,
            primary_chunk_seconds: 1.5,
            aux_chunk_seconds: 1.0,
        };
        settings.keyframe_interval_seconds = 4.0;
        settings.preflight_timeout_seconds = 90;
        settings.worker_profile = true;

        let effective = save_to_dir(dir.path(), &settings).unwrap();
        assert_eq!(effective, settings.sanitized());

        let text = fs::read_to_string(dir.path().join(MULTI_GPU_SETTINGS_FILE)).unwrap();
        assert!(text.contains("\n  \""), "expected pretty JSON: {text}");
        let value: serde_json::Value = serde_json::from_str(&text).unwrap();
        let obj = value.as_object().unwrap();
        for key in [
            "version",
            "enabled",
            "disabledDevices",
            "primaryDevice",
            "includeIntegrated",
            "maxDevices",
            "schedule",
            "keyframeIntervalSeconds",
            "preflightTimeoutSeconds",
            "workerProfile",
        ] {
            assert!(obj.contains_key(key), "missing key {key} in {text}");
        }
        assert_eq!(obj["version"], 1);
        let schedule = obj["schedule"].as_object().unwrap();
        for key in ["sampleSeconds", "primaryChunkSeconds", "auxChunkSeconds"] {
            assert!(schedule.contains_key(key), "missing schedule key {key}");
        }
        let disabled = obj["disabledDevices"][0].as_object().unwrap();
        for key in ["index", "vendorId", "deviceId", "name"] {
            assert!(disabled.contains_key(key), "missing device key {key}");
        }

        let loaded = load_from_dir(dir.path()).unwrap();
        assert_eq!(loaded, effective);
    }

    #[test]
    fn partial_and_unknown_fields_are_lenient() {
        let settings: MultiGpuSettings = serde_json::from_str(
            r#"{"enabled":false,"schedule":{"sampleSeconds":3},"bogus":{"nested":true}}"#,
        )
        .unwrap();
        let s = settings.sanitized();
        let d = MultiGpuSettings::default();
        assert!(!s.enabled);
        assert_eq!(s.schedule.sample_seconds, 3.0);
        assert_eq!(
            s.schedule.primary_chunk_seconds,
            d.schedule.primary_chunk_seconds
        );
        assert_eq!(s.schedule.aux_chunk_seconds, d.schedule.aux_chunk_seconds);
        assert_eq!(s.include_integrated, d.include_integrated);
        assert_eq!(s.max_devices, d.max_devices);
        assert_eq!(s.primary_device, d.primary_device);
        assert_eq!(s.keyframe_interval_seconds, d.keyframe_interval_seconds);
        assert_eq!(s.preflight_timeout_seconds, d.preflight_timeout_seconds);
        assert_eq!(s.worker_profile, d.worker_profile);

        // Empty object -> defaults.
        let empty: MultiGpuSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(empty.sanitized(), d);
    }

    #[test]
    fn sanitize_clamps_table() {
        let base = MultiGpuSettings::default();
        let kf = |v: f64| {
            MultiGpuSettings {
                keyframe_interval_seconds: v,
                ..base.clone()
            }
            .sanitized()
            .keyframe_interval_seconds
        };
        assert_eq!(kf(f64::NAN), 2.0);
        assert_eq!(kf(f64::INFINITY), 2.0);
        assert_eq!(kf(f64::NEG_INFINITY), 2.0);
        assert_eq!(kf(0.0), 1.0);
        assert_eq!(kf(0.4), 1.0);
        assert_eq!(kf(1.4), 1.0);
        assert_eq!(kf(1.5), 2.0);
        assert_eq!(kf(2.5), 3.0);
        assert_eq!(kf(10.6), 10.0);
        assert_eq!(kf(1e9), 10.0);

        let md = |v: Option<u32>| {
            MultiGpuSettings {
                max_devices: v,
                ..base.clone()
            }
            .sanitized()
            .max_devices
        };
        assert_eq!(md(Some(0)), Some(2));
        assert_eq!(md(Some(1)), Some(2));
        assert_eq!(md(Some(2)), Some(2));
        assert_eq!(md(Some(16)), Some(16));
        assert_eq!(md(Some(17)), Some(16));
        assert_eq!(md(Some(99)), Some(16));
        assert_eq!(md(None), None);

        let pf = |v: u32| {
            MultiGpuSettings {
                preflight_timeout_seconds: v,
                ..base.clone()
            }
            .sanitized()
            .preflight_timeout_seconds
        };
        assert_eq!(pf(0), 10);
        assert_eq!(pf(9), 10);
        assert_eq!(pf(10), 10);
        assert_eq!(pf(600), 600);
        assert_eq!(pf(601), 600);
        assert_eq!(pf(u32::MAX), 600);

        let sched = |s: f64, p: f64, a: f64| {
            MultiGpuSettings {
                schedule: ScheduleSettings {
                    sample_seconds: s,
                    primary_chunk_seconds: p,
                    aux_chunk_seconds: a,
                },
                ..base.clone()
            }
            .sanitized()
            .schedule
        };
        let d = ScheduleSettings::default();
        for non_finite in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(sched(non_finite, non_finite, non_finite), d);
        }
        assert_eq!(
            sched(0.0, 0.0, 0.0),
            ScheduleSettings {
                sample_seconds: 0.25,
                primary_chunk_seconds: 0.5,
                aux_chunk_seconds: 0.5,
            }
        );
        assert_eq!(
            sched(-5.0, -5.0, -5.0),
            ScheduleSettings {
                sample_seconds: 0.25,
                primary_chunk_seconds: 0.5,
                aux_chunk_seconds: 0.5,
            }
        );
        assert_eq!(
            sched(1e9, 1e9, 1e9),
            ScheduleSettings {
                sample_seconds: 10.0,
                primary_chunk_seconds: 10.0,
                aux_chunk_seconds: 10.0,
            }
        );

        let versioned = MultiGpuSettings {
            version: 7,
            ..base.clone()
        }
        .sanitized();
        assert_eq!(versioned.version, 1);
    }

    #[test]
    fn sanitize_is_idempotent_and_default_is_fixed_point() {
        let default = MultiGpuSettings::default();
        assert_eq!(default, default.clone().sanitized());

        let messy = MultiGpuSettings {
            version: 9,
            enabled: false,
            disabled_devices: vec![
                reference(1, 2, 0, "a"),
                reference(1, 2, 0, "dupe"),
                reference(3, 4, 1, "b"),
            ],
            primary_device: Some(reference(3, 4, 1, "b")),
            include_integrated: false,
            max_devices: Some(999),
            schedule: ScheduleSettings {
                sample_seconds: -1.0,
                primary_chunk_seconds: 1e9,
                aux_chunk_seconds: f64::NAN,
            },
            keyframe_interval_seconds: 99.0,
            preflight_timeout_seconds: 0,
            worker_profile: true,
        };
        let once = messy.sanitized();
        let twice = once.clone().sanitized();
        assert_eq!(once, twice);
    }

    #[test]
    fn disabled_devices_dedupe_and_truncate() {
        let first = reference(1, 2, 3, "first");
        let duplicate = reference(1, 2, 3, "second");
        let settings = MultiGpuSettings {
            disabled_devices: vec![first.clone(), duplicate],
            ..Default::default()
        }
        .sanitized();
        assert_eq!(settings.disabled_devices, vec![first]);

        let many: Vec<DeviceRef> = (0..40)
            .map(|i| reference(0x1000 + i, i, i, &format!("dev {i}")))
            .collect();
        let settings = MultiGpuSettings {
            disabled_devices: many,
            ..Default::default()
        }
        .sanitized();
        assert_eq!(settings.disabled_devices.len(), MAX_DISABLED_DEVICES);
        assert_eq!(settings.disabled_devices[0].index, 0);
        assert_eq!(
            settings.disabled_devices[MAX_DISABLED_DEVICES - 1].index,
            (MAX_DISABLED_DEVICES - 1) as u32
        );
    }

    #[test]
    fn device_ref_matches_twins_and_renumbered_cards() {
        // Twin cards: same vendor/device/name, different enumeration indices.
        let twin_a = dev(0, 0x10de, 0x2204, "RTX 3080");
        let twin_b = dev(1, 0x10de, 0x2204, "RTX 3080");
        let twins = [twin_a.clone(), twin_b.clone()];
        let ref_a = reference(0x10de, 0x2204, 0, "RTX 3080");
        let ref_b = reference(0x10de, 0x2204, 1, "RTX 3080");
        assert!(ref_a.matches(&twin_a, &twins));
        assert!(!ref_a.matches(&twin_b, &twins));
        assert!(ref_b.matches(&twin_b, &twins));
        assert!(!ref_b.matches(&twin_a, &twins));
        // Stale index with twins: matches neither.
        let stale = reference(0x10de, 0x2204, 5, "RTX 3080");
        assert!(!stale.matches(&twin_a, &twins));
        assert!(!stale.matches(&twin_b, &twins));

        // Unique vendor/device fallback after driver renumbering.
        let renumbered = dev(5, 0x1002, 0x73bf, "Radeon RX 6800");
        let unique = [renumbered.clone()];
        let ref_old_index = reference(0x1002, 0x73bf, 0, "old name");
        assert!(ref_old_index.matches(&renumbered, &unique));
        // Name is irrelevant.
        assert!(reference(0x1002, 0x73bf, 5, "different name").matches(&renumbered, &unique));
        // Different vendor/device never matches.
        assert!(!reference(0x10de, 0x73bf, 5, "x").matches(&renumbered, &unique));
        assert!(!reference(0x1002, 0x73c0, 5, "x").matches(&renumbered, &unique));

        // `from_device` maps the live enumeration index/ids/name 1:1.
        let built = DeviceRef::from_device(&dev(7, 0x10de, 0x2684, "RTX"));
        assert_eq!(built, reference(0x10de, 0x2684, 7, "RTX"));
        assert!(built.matches(&dev(7, 0x10de, 0x2684, "RTX"), &[]));
    }

    #[test]
    fn unknown_version_logs_but_parses() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(MULTI_GPU_SETTINGS_FILE),
            r#"{"version":2,"enabled":false}"#,
        )
        .unwrap();
        let loaded = load_from_dir(dir.path()).unwrap();
        assert_eq!(loaded.version, 1);
        assert!(!loaded.enabled);
        assert_eq!(loaded.preflight_timeout_seconds, 60);
    }

    #[test]
    fn serialize_matches_canonical_shape() {
        let value = serde_json::to_value(MultiGpuSettings::default()).unwrap();
        let expected = serde_json::json!({
            "version": 1,
            "enabled": true,
            "disabledDevices": [],
            "primaryDevice": null,
            "includeIntegrated": true,
            "maxDevices": null,
            "schedule": {
                "sampleSeconds": 2.0,
                "primaryChunkSeconds": 2.5,
                "auxChunkSeconds": 2.0,
            },
            "keyframeIntervalSeconds": 2.0,
            "preflightTimeoutSeconds": 60,
            "workerProfile": false,
        });
        assert_eq!(value, expected);
    }
}
