prpr::tl_file!("render");

use crate::Path;
use anyhow::{bail, Context, Result};
use macroquad::{
    miniquad::{
        MipmapFilter, RenderPass as MQRenderPass, Texture, TextureFormat, TextureParams,
        TextureWrap,
    },
    prelude::*,
    window::miniquad_context,
};
use prpr::{
    config::{ChallengeModeColor, Config, Mods},
    core::MSRenderTarget,
    ext::SafeTexture,
    fs,
    info::ChartInfo,
    scene::{BasicPlayer, GameMode, GameScene, LoadingScene},
    time::TimeManager,
    ui::{FontArc, TextPainter},
    Main,
};
use sasa::AudioClip;
use serde::{Deserialize, Serialize};
use std::{
    cell::Cell,
    collections::VecDeque,
    io::{BufRead, Read, Write},
    ops::DerefMut,
    path::PathBuf,
    process::{Command, Stdio},
    rc::Rc,
    sync::{
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
        mpsc, Condvar, Mutex,
    },
    time::{Duration, Instant},
};
use std::{ffi::OsStr, fmt::Write as _};
use tempfile::NamedTempFile;

const POOL_TARGET_BYTES: usize = 256 << 20;
const ENCODER_PROBE_TIMEOUT: Duration = Duration::from_secs(15);
const ENCODER_PROBE_STDERR_LIMIT: usize = 64 << 10;

#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
#[serde(default)]
pub struct RenderConfig {
    pub resolution: (u32, u32),
    pub ffmpeg_preset: String,
    pub ending_length: f64,
    pub disable_loading: bool,
    pub audio_delay_frames: i32,
    pub chart_debug: bool,
    pub flid_x: bool,
    pub chart_ratio: f32,
    pub buffer_size: f32,
    pub combo: String,
    pub fps: u32,
    pub hardware_accel: bool,
    pub multi_gpu: bool,
    pub video_codec: String,
    pub encoder: String,
    pub show_progress_text: bool,
    pub show_time_text: bool,
    pub target_audio: u32,
    pub autoplay: Option<bool>,
    pub bitrate_control: String,
    pub bitrate: String,
    pub watermark: String,
    pub background: bool,
    pub video: bool,
    pub audio_bit: Option<u32>,
    pub audio_format: String,

    pub aggressive: bool,
    pub challenge_color: ChallengeModeColor,
    pub challenge_rank: u32,
    pub disable_effect: bool,
    pub double_hint: bool,
    pub fxaa: bool,
    pub note_scale: f32,
    pub particle: bool,
    pub player_avatar: Option<String>,
    pub player_name: String,
    pub player_rks: f32,
    pub sample_count: u32,
    pub res_pack_path: Option<String>,
    pub speed: f32,
    pub volume_music: f32,
    pub volume_sfx: f32,

    pub hand_split: bool,
    pub note_speed_factor: f32,
    pub bar: bool,
    pub score_aim: bool,

    pub ui_score: bool,
    pub ui_combo: bool,
    pub ui_name: bool,
    pub ui_level: bool,
    pub ui_line: bool,
    pub ui_pb: bool,
    pub ui_pause: bool,

    pub ffmpeg_thread: bool,
}

impl Default for RenderConfig {
    fn default() -> Self {
        Self {
            resolution: (1920, 1080),
            ffmpeg_preset: "medium p4 balanced".to_string(),
            ending_length: -2.0,
            disable_loading: true,
            chart_debug: false,
            audio_delay_frames: 0,
            flid_x: false,
            chart_ratio: 1.0,
            buffer_size: 256.0,
            combo: "AUTOPLAY".to_string(),
            fps: 60,
            hardware_accel: true,
            multi_gpu: false,
            video_codec: "h264".to_string(),
            encoder: "auto".to_string(),
            show_progress_text: false,
            show_time_text: false,
            target_audio: 44100,
            autoplay: None,
            bitrate_control: "CRF".to_string(),
            bitrate: "28".to_string(),
            watermark: "".to_string(),
            background: false,
            aggressive: false,
            challenge_color: ChallengeModeColor::Golden,
            challenge_rank: 45,
            disable_effect: false,
            double_hint: true,
            fxaa: false,
            note_scale: 1.0,
            particle: true,
            player_avatar: None,
            player_name: "".to_string(),
            player_rks: 15.0,
            sample_count: 4,
            res_pack_path: None,
            speed: 1.0,
            volume_music: 1.0,
            volume_sfx: 1.0,
            hand_split: false,
            note_speed_factor: 1.0,
            video: false,
            audio_bit: None,
            audio_format: "flac".to_string(),
            ui_score: true,
            ui_combo: true,
            ui_name: true,
            ui_level: true,
            ui_line: true,
            ui_pb: true,
            ui_pause: true,
            bar: false,
            score_aim: false,

            ffmpeg_thread: false,
        }
    }
}

impl RenderConfig {
    pub fn to_config(&self) -> Config {
        Config {
            aggressive: self.aggressive,
            challenge_color: self.challenge_color.clone(),
            challenge_rank: self.challenge_rank,
            disable_effect: self.disable_effect,
            double_hint: self.double_hint,
            fxaa: self.fxaa,
            note_scale: self.note_scale,
            particle: self.particle,
            player_name: self.player_name.clone(),
            player_rks: self.player_rks,
            sample_count: self.sample_count,
            res_pack_path: self.res_pack_path.clone(),
            speed: self.speed,
            volume_music: self.volume_music,
            volume_sfx: self.volume_sfx,
            chart_debug: self.chart_debug,
            chart_ratio: self.chart_ratio,
            buffer_size: self.buffer_size,
            combo: self.combo.clone(),
            flid_x: self.flid_x,
            show_progress_text: self.show_progress_text,
            show_time_text: self.show_time_text,
            autoplay: self.autoplay,
            watermark: self.watermark.clone(),
            background: self.background,
            disable_loading: self.disable_loading,
            hand_split: self.hand_split,
            note_speed_factor: self.note_speed_factor,

            ui_score: self.ui_score,
            ui_combo: self.ui_combo,
            ui_name: self.ui_name,
            ui_level: self.ui_level,
            ui_line: self.ui_line,
            ui_pb: self.ui_pb,
            ui_pause: self.ui_pause,
            bar: self.bar,
            score_aim: self.score_aim,
            ..Default::default()
        }
    }
}

#[derive(Deserialize, Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct RenderParams {
    pub path: PathBuf,
    pub info: ChartInfo,
    pub config: RenderConfig,
    /// Host policy snapshot filled by `Task::new`; `serde(default)` keeps old
    /// frontend payloads and direct `render` launches working.
    #[serde(default)]
    pub(crate) multi_gpu_settings: crate::multi_gpu::MultiGpuSettings,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct DeviceProgress {
    pub name: String,
    pub fps: f64,
    /// Frames this device has contributed so far.
    pub frames: u64,
    /// Frames allotted to this device for the run.
    pub assigned: u64,
}

#[derive(Serialize, Deserialize)]
pub enum IPCEvent {
    StartMixing,
    StartRender(u64),
    Frame,
    Frames(u64, f64),
    EncoderFps(f64),
    MultiProgress {
        frames: u64,
        fps: f64,
        devices: Vec<DeviceProgress>,
    },
    Done(f64),
}

struct FramePipeline {
    pool: Vec<Vec<u8>>,
    pool_addrs: Vec<usize>,
    free_pool: Mutex<(Vec<usize>, Option<String>)>, // (free buffers, writer error)
    free_cv: Condvar,
    jobq: Mutex<(VecDeque<usize>, bool)>, // (queue, stopped)
    jobq_cv: Condvar,
    /// How often / how long the render thread had to wait for a free buffer.
    acquire_blocks: AtomicU64,
    acquire_wait_ns: AtomicU64,
    acquire_max_ns: AtomicU64,
    /// Deepest writer backlog ever observed, in frames.
    queue_max: AtomicUsize,
    /// Time spent inside `write_all` (i.e. blocked on the ffmpeg pipe).
    write: WriteStats,
}

const V_NV: [&str; 3] = ["h264_nvenc", "hevc_nvenc", "av1_nvenc"];
const V_QSV: [&str; 3] = ["h264_qsv", "hevc_qsv", "av1_qsv"];
const V_AMF: [&str; 3] = ["h264_amf", "hevc_amf", "av1_amf"];
const V_VK: [&str; 3] = ["h264_vulkan", "hevc_vulkan", "av1_vulkan"];
const ENCODER_NAMES: [&str; 16] = [
    "h264_nvenc",
    "hevc_nvenc",
    "av1_nvenc",
    "h264_qsv",
    "hevc_qsv",
    "av1_qsv",
    "h264_amf",
    "hevc_amf",
    "av1_amf",
    "h264_vulkan",
    "hevc_vulkan",
    "av1_vulkan",
    "libx264",
    "libx265",
    "libsvtav1",
    "libaom-av1",
];

#[derive(Clone, Copy, Default)]
struct EncoderAvailability {
    avail: [bool; ENCODER_NAMES.len()],
}

impl EncoderAvailability {
    fn get(&self, name: &str) -> bool {
        ENCODER_NAMES
            .iter()
            .position(|&n| n == name)
            .is_some_and(|i| self.avail[i])
    }

    fn set(&mut self, name: &str, ok: bool) {
        if let Some(i) = ENCODER_NAMES.iter().position(|&n| n == name) {
            self.avail[i] = ok;
        }
    }
}

#[cfg(target_os = "windows")]
mod hw_detect {
    use std::path::Path;
    use winreg::{enums::HKEY_LOCAL_MACHINE, RegKey};

    fn has_provider(class: &str, needle: &str) -> bool {
        let Ok(key) = RegKey::predef(HKEY_LOCAL_MACHINE)
            .open_subkey(format!(r"SYSTEM\CurrentControlSet\Control\Class\{class}"))
        else {
            return false;
        };
        key.enum_keys().filter_map(|x| x.ok()).any(|name| {
            key.open_subkey(name)
                .ok()
                .and_then(|k| k.get_value::<String, _>("ProviderName").ok())
                .is_some_and(|p| p.to_lowercase().contains(needle))
        })
    }

    pub fn detect_nvidia() -> bool {
        has_provider("{4d36e968-e325-11ce-bfc1-08002be10318}", "nvidia")
            || Path::new(r"C:\Windows\System32\nvcuda.dll").exists()
            || std::process::Command::new("nvidia-smi").output().is_ok()
    }

    pub fn detect_intel_qsv() -> bool {
        has_provider("{4d36e968-e325-11ce-bfc1-08002be10318}", "intel")
            || has_provider("{4d36e97d-e325-11ce-bfc1-08002be10318}", "intel")
    }

    pub fn detect_amd() -> bool {
        Path::new(r"C:\Windows\System32\amdvlk64.dll").exists()
            || Path::new(r"C:\Windows\System32\amfrt64.dll").exists()
    }

    pub fn detect_vulkan() -> bool {
        Path::new(r"C:\Windows\System32\vulkan-1.dll").exists()
    }
}

#[cfg(target_os = "linux")]
mod hw_detect {
    use std::path::Path;

    fn vainfo_contains(needle: &str) -> bool {
        std::process::Command::new("vainfo")
            .output()
            .map(|out| String::from_utf8_lossy(&out.stdout).contains(needle))
            .unwrap_or(false)
    }

    pub fn detect_nvidia() -> bool {
        Path::new("/dev/nvidia0").exists()
            || std::process::Command::new("nvidia-smi").status().is_ok()
    }

    pub fn detect_intel_qsv() -> bool {
        Path::new("/dev/dri/renderD128").exists() && vainfo_contains("VAProfileH264")
    }

    pub fn detect_amd() -> bool {
        Path::new("/dev/kfd").exists() && vainfo_contains("AMD")
    }

    pub fn detect_vulkan() -> bool {
        Path::new("/usr/share/vulkan/icd.d").exists()
            || Path::new("/etc/vulkan/icd.d").exists()
            || Path::new("/usr/local/share/vulkan/icd.d").exists()
    }
}

#[cfg(target_os = "macos")]
mod hw_detect {
    fn profiler_contains(needle: &str) -> bool {
        std::process::Command::new("system_profiler")
            .args(["SPDisplaysDataType"])
            .output()
            .map(|out| String::from_utf8_lossy(&out.stdout).contains(needle))
            .unwrap_or(false)
    }

    pub fn detect_nvidia() -> bool {
        profiler_contains("NVIDIA")
    }

    pub fn detect_intel_qsv() -> bool {
        profiler_contains("Intel")
    }

    pub fn detect_amd() -> bool {
        profiler_contains("AMD")
    }

    pub fn detect_vulkan() -> bool {
        std::process::Command::new("sh")
            .arg("-c")
            .arg("ls /usr/local/lib/libMoltenVK.dylib 2>/dev/null || ls /opt/homebrew/lib/libMoltenVK.dylib 2>/dev/null || ls ~/Library/Frameworks/libMoltenVK.dylib 2>/dev/null")
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
}

pub async fn build_player(config: &RenderConfig) -> Result<BasicPlayer> {
    Ok(BasicPlayer {
        avatar: if let Some(path) = &config.player_avatar {
            Some(SafeTexture::from(Texture2D::from_file_with_format(
                &tokio::fs::read(path)
                    .await
                    .with_context(|| tl!("load-avatar-failed"))?,
                None,
            )))
        } else {
            None
        },
        id: 0,
        rks: config.player_rks,
    })
}

const DX_DEVICE: &str = "dx";

pub(crate) fn cmd_hidden(program: impl AsRef<OsStr>) -> Command {
    let cmd = Command::new(program);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        let mut cmd = cmd;
        cmd.creation_flags(0x08000000);
        cmd
    }
    #[cfg(not(target_os = "windows"))]
    cmd
}

#[derive(Clone, Copy)]
struct DxEncoder {
    name: &'static str,
    hw: &'static str,
    pix: &'static str,
}

/// Serializes ffmpeg's Vulkan-device probes; concurrent `-init_hw_device
/// vulkan` probe processes race on the same device instance.
static VULKAN_PROBE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct VulkanProbeGuard {
    _guard: std::sync::MutexGuard<'static, ()>,
}

impl VulkanProbeGuard {
    fn acquire() -> Self {
        Self {
            _guard: VULKAN_PROBE_LOCK
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner()),
        }
    }
}

/// One ffmpeg probe command covers vendor/NVENC/QSV/AMF, Vulkan and DX12
/// upload encoders.  `dx` selects the DX12 device-init variant.
fn probe_encoder(ffmpeg: &Path, encoder: &str, dx: Option<DxEncoder>) -> Result<(bool, String)> {
    let _vulkan_guard =
        (dx.is_none() && encoder.ends_with("_vulkan")).then(VulkanProbeGuard::acquire);
    let mut cmd = cmd_hidden(ffmpeg);
    cmd.args(["-nostdin"]);
    if let Some(enc) = dx {
        let device = format!("{}={}", enc.hw, DX_DEVICE);
        cmd.args([
            "-init_hw_device",
            device.as_str(),
            "-filter_hw_device",
            DX_DEVICE,
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=640x360:rate=30:duration=0.3",
            "-vf",
            "format=nv12,hwupload",
            "-c:v",
            enc.name,
            "-pix_fmt",
            enc.pix,
            "-bf",
            "0",
            "-f",
            "null",
            "-",
            "-loglevel",
            "error",
            "-hide_banner",
        ]);
    } else if encoder.ends_with("_vulkan") {
        cmd.args([
            "-init_hw_device",
            "vulkan=vk",
            "-f",
            "lavfi",
            "-i",
            "testsrc=duration=0.1:size=320x240:rate=30",
            "-filter_hw_device",
            "vk",
            "-vf",
            "format=nv12,hwupload",
            "-c:v",
            encoder,
            "-f",
            "null",
            "-",
            "-loglevel",
            "warning",
            "-hide_banner",
        ]);
    } else {
        cmd.args([
            "-f",
            "lavfi",
            "-i",
            "testsrc2=size=320x240:rate=30:duration=0.3",
            "-c:v",
            encoder,
            "-f",
            "null",
            "-",
            "-loglevel",
            "warning",
            "-hide_banner",
        ]);
    }

    run_encoder_probe(cmd, encoder, ENCODER_PROBE_TIMEOUT)
}

fn run_encoder_probe(mut cmd: Command, encoder: &str, timeout: Duration) -> Result<(bool, String)> {
    let mut child = cmd
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| format!("Failed to start encoder test for {}", encoder))?;
    let mut stderr = child
        .stderr
        .take()
        .context("Failed to capture encoder probe output")?;
    let stderr_reader = match std::thread::Builder::new()
        .name(format!("encoder-probe-stderr-{encoder}"))
        .spawn(move || {
            let mut captured = Vec::with_capacity(ENCODER_PROBE_STDERR_LIMIT);
            let mut chunk = [0u8; 4096];
            loop {
                let Ok(read) = stderr.read(&mut chunk) else {
                    break;
                };
                if read == 0 {
                    break;
                }
                let remaining = ENCODER_PROBE_STDERR_LIMIT.saturating_sub(captured.len());
                captured.extend_from_slice(&chunk[..read.min(remaining)]);
            }
            captured
        }) {
        Ok(reader) => reader,
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error).context("Failed to start encoder probe output reader");
        }
    };

    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(25));
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = stderr_reader.join();
                return Err(error)
                    .with_context(|| format!("Failed while testing encoder {}", encoder));
            }
        }
    };
    let stderr = stderr_reader
        .join()
        .map_err(|_| anyhow::anyhow!("Encoder probe output reader panicked"))?;
    let stderr = String::from_utf8_lossy(&stderr).into_owned();
    match status {
        Some(status) => Ok((status.success(), stderr)),
        None => Ok((
            false,
            format!(
                "Encoder test timed out after {} seconds.\n{}",
                timeout.as_secs_f64(),
                stderr
            ),
        )),
    }
}

fn probe_dx(ffmpeg: &Path, enc: DxEncoder) -> bool {
    matches!(probe_encoder(ffmpeg, enc.name, Some(enc)), Ok((true, _)))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum EncoderKind {
    Nvenc,
    Qsv,
    Amf,
    Vulkan,
    Dx12,
    Software,
}

impl EncoderKind {
    fn of(name: &str) -> Self {
        if name.ends_with("_nvenc") {
            Self::Nvenc
        } else if name.ends_with("_qsv") {
            Self::Qsv
        } else if name.ends_with("_amf") {
            Self::Amf
        } else if name.ends_with("_vulkan") {
            Self::Vulkan
        } else if name.ends_with("_d3d12va") {
            Self::Dx12
        } else {
            Self::Software
        }
    }
}

fn codec_index(codec: &str) -> usize {
    match codec {
        "hevc" => 1,
        "av1" => 2,
        _ => 0,
    }
}

/// Shared writer-thread counters for both the NV12 and RGBA handoff paths.
#[derive(Default)]
struct WriteStats {
    write_ns: AtomicU64,
    write_count: AtomicU64,
    write_max_ns: AtomicU64,
}

impl WriteStats {
    fn record_write<W: Write + ?Sized>(
        &self,
        output: &mut W,
        bytes: &[u8],
    ) -> std::io::Result<u64> {
        let start = Instant::now();
        output.write_all(bytes)?;
        let elapsed = start.elapsed().as_nanos() as u64;
        self.write_ns.fetch_add(elapsed, Ordering::Relaxed);
        self.write_count.fetch_add(1, Ordering::Relaxed);
        self.write_max_ns.fetch_max(elapsed, Ordering::Relaxed);
        Ok(elapsed)
    }
}

struct Handoff<'a> {
    label: &'a str,
    slots: usize,
    frame_bytes: usize,
    blocked: u64,
    wait_ns: u64,
    wait_max_ns: u64,
    queue_max: usize,
    write: &'a WriteStats,
}

fn handoff_summary(h: &Handoff<'_>) -> String {
    let writes = h.write.write_count.load(Ordering::Relaxed).max(1);
    let write_ns = h.write.write_ns.load(Ordering::Relaxed).max(1);
    format!(
        "{} {} slots x {:.1} MiB, blocked {}x {:.2}s (max {:.1}ms), queue max {}, write {}x {:.2}s (max {:.1}ms, {:.0} MiB/s)",
        h.label,
        h.slots,
        h.frame_bytes as f64 / (1 << 20) as f64,
        h.blocked,
        h.wait_ns as f64 / 1e9,
        h.wait_max_ns as f64 / 1e6,
        h.queue_max,
        writes,
        write_ns as f64 / 1e9,
        h.write.write_max_ns.load(Ordering::Relaxed) as f64 / 1e6,
        (writes as f64 * h.frame_bytes as f64) / (write_ns as f64 / 1e9) / (1 << 20) as f64,
    )
}

/// Bind a loopback TCP listener for the raw video input.
pub fn drain_stderr<R>(stderr: R) -> std::thread::JoinHandle<String>
where
    R: std::io::Read + Send + 'static,
{
    drain_stderr_with_progress(stderr, std::sync::Arc::new(AtomicU64::new(0)))
}

pub fn drain_stderr_with_progress<R>(
    mut stderr: R,
    frames_written: std::sync::Arc<AtomicU64>,
) -> std::thread::JoinHandle<String>
where
    R: std::io::Read + Send + 'static,
{
    const LIMIT: usize = 64 * 1024;
    std::thread::Builder::new()
        .name("ffmpeg-progress".to_owned())
        .spawn(move || {
            let mut collected: Vec<u8> = Vec::new();
            let mut line: Vec<u8> = Vec::new();
            let mut buf = [0u8; 8192];
            let mut last_sent = f64::NAN;
            loop {
                match stderr.read(&mut buf) {
                    Ok(0) | Err(_) => break,
                    Ok(n) => {
                        for &b in &buf[..n] {
                            if b != b'\n' && b != b'\r' {
                                line.push(b);
                                continue;
                            }
                            if let Some(n) = parse_progress(&line, "frame=") {
                                frames_written.store(n as u64, Ordering::Relaxed);
                            }
                            if let Some(fps) = parse_progress(&line, "fps=") {
                                if fps > 0.0 && fps != last_sent {
                                    last_sent = fps;
                                    crate::ipc::client::send(IPCEvent::EncoderFps(fps));
                                }
                            } else if !is_progress_line(&line) && collected.len() < LIMIT {
                                let room = LIMIT - collected.len();
                                collected.extend_from_slice(&line[..line.len().min(room)]);
                                collected.push(b'\n');
                            }
                            line.clear();
                        }
                    }
                }
            }
            String::from_utf8_lossy(&collected).into_owned()
        })
        .expect("failed to spawn ffmpeg progress reader")
}

fn parse_progress(line: &[u8], key: &str) -> Option<f64> {
    let rest = std::str::from_utf8(line)
        .ok()?
        .strip_prefix(key)?
        .trim_start();
    let end = rest
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(rest.len());
    rest[..end].parse().ok()
}

fn is_progress_line(line: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(line) else {
        return false;
    };
    let Some((key, _)) = text.split_once('=') else {
        return false;
    };
    matches!(
        key,
        "frame"
            | "fps"
            | "bitrate"
            | "total_size"
            | "out_time_us"
            | "out_time_ms"
            | "out_time"
            | "dup_frames"
            | "drop_frames"
            | "speed"
            | "progress"
    ) || key.starts_with("stream_")
}

pub fn find_ffmpeg() -> Result<Option<String>> {
    fn test(path: impl AsRef<OsStr>) -> bool {
        let path = Path::new(path.as_ref());
        path.is_file()
            && cmd_hidden(path)
                .arg("-version")
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .is_ok()
    }

    let ffmpeg_exe = if cfg!(target_os = "windows") {
        "ffmpeg.exe"
    } else {
        "ffmpeg"
    };

    let exe_dir = std::env::current_exe()?
        .parent()
        .expect("Executable should have parent directory")
        .to_owned();
    let bundled_ffmpeg = exe_dir.join(ffmpeg_exe);
    if test(&bundled_ffmpeg) {
        return Ok(Some(bundled_ffmpeg.to_string_lossy().into_owned()));
    }

    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(ffmpeg_exe);
            if test(&candidate) {
                return Ok(Some(candidate.to_string_lossy().into_owned()));
            }
        }
    }

    eprintln!("Failed to find global ffmpeg. Using bundled ffmpeg");
    Ok(None)
}

pub(crate) fn new_plane(w: u32, h: u32, format: TextureFormat) -> RenderTarget {
    let quad_context = miniquad_context();
    let texture = Texture::new_render_texture(
        quad_context,
        TextureParams {
            width: w,
            height: h,
            format,
            filter: FilterMode::Nearest,
            wrap: TextureWrap::Clamp,
            mipmap_filter: MipmapFilter::None,
        },
    );
    RenderTarget {
        texture: Texture2D::from_miniquad_texture(texture),
        render_pass: MQRenderPass::new(quad_context, texture, None),
    }
}

fn yuv_material(fragment: &str) -> Result<Material> {
    load_material(
        yuv_shader::VERTEX,
        fragment,
        MaterialParams {
            pipeline_params: PipelineParams::default(),
            uniforms: Vec::new(),
            textures: vec!["tex".to_owned()],
        },
    )
    .map_err(|e| anyhow::anyhow!("{e:?}"))
}

pub(crate) struct YuvTarget {
    y: RenderTarget,
    uv: RenderTarget,
    y_material: Material,
    uv_material: Material,
    pub(crate) y_index: usize,
    pub(crate) uv_index: usize,
}

impl YuvTarget {
    pub(crate) fn new(w: u32, h: u32) -> Result<Self> {
        let y = new_plane(w, h, TextureFormat::Alpha);
        let uv = new_plane(w / 2, h / 2, TextureFormat::LuminanceAlpha);
        Ok(Self {
            y_index: y.texture.raw_miniquad_texture_handle().gl_internal_id() as usize,
            uv_index: uv.texture.raw_miniquad_texture_handle().gl_internal_id() as usize,
            y,
            uv,
            y_material: yuv_material(yuv_shader::Y)?,
            uv_material: yuv_material(yuv_shader::UV)?,
        })
    }

    pub(crate) fn convert(&self, src: &RenderTarget) {
        self.y_material.set_texture("tex", src.texture);
        self.uv_material.set_texture("tex", src.texture);
        let vertices = [
            Vertex::new(-1., -1., 0., 0., 0., WHITE),
            Vertex::new(1., -1., 0., 1., 0., WHITE),
            Vertex::new(-1., 1., 0., 0., 1., WHITE),
            Vertex::new(1., 1., 0., 1., 1., WHITE),
        ];
        let indices = [0u16, 2, 3, 0, 1, 3];
        let previous = unsafe { get_internal_gl() }.quad_gl.get_viewport();
        for (material, target) in [(&self.y_material, &self.y), (&self.uv_material, &self.uv)] {
            gl_use_material(*material);
            let quad = unsafe { get_internal_gl() }.quad_gl;
            quad.scissor(None);
            quad.viewport(None);
            quad.render_pass(Some(target.render_pass));
            quad.draw_mode(DrawMode::Triangles);
            quad.geometry(&vertices, &indices);
            unsafe { get_internal_gl() }.flush();
            gl_use_default_material();
        }
        let quad = unsafe { get_internal_gl() }.quad_gl;
        quad.render_pass(Some(src.render_pass));
        quad.viewport(previous);
    }
}

struct SendVideoContext(crate::vulkan_video::VideoContext);
unsafe impl Send for SendVideoContext {}

struct VulkanPipe {
    job_tx: mpsc::Sender<(u64, usize)>,
    nv12_raw: Vec<u64>,
    copy_signals: Vec<u64>,
    free: VecDeque<usize>,
    free_rx: mpsc::Receiver<usize>,
}

#[derive(Default)]
struct Nv12Stats {
    /// Frames handed to the writer thread but not yet written to ffmpeg.
    outstanding: AtomicUsize,
    queue_max: AtomicUsize,
    write: WriteStats,
    /// Times the render thread had to wait for a readback slot to come back.
    slot_blocks: AtomicU64,
    slot_wait_ns: AtomicU64,
    slot_wait_max_ns: AtomicU64,
    error: Mutex<Option<String>>,
}

impl Nv12Stats {
    fn error(&self) -> Option<String> {
        self.error.lock().unwrap().clone()
    }

    fn hand_off(&self, tx: &mpsc::Sender<(u64, usize)>, index: u64, slot: usize) -> Result<()> {
        let outstanding = self.outstanding.fetch_add(1, Ordering::Relaxed) + 1;
        self.queue_max.fetch_max(outstanding, Ordering::Relaxed);
        tx.send((index, slot))
            .map_err(|_| anyhow::anyhow!("NV12 writer stopped before accepting frame {index}"))
    }
}

struct Nv12Pipe {
    readback: crate::vulkan_readback::Nv12Readback,
    free: VecDeque<usize>,
    free_rx: mpsc::Receiver<usize>,
    /// (output frame index, readback slot) recorded into this offscreen
    /// command-ring slot.  A frame is handed to the writer only after
    /// `begin_offscreen_frame` has waited on that slot's fence, i.e. the GPU
    /// copy into the staging mapping is complete.
    in_flight: [Option<(u64, usize)>; 2],
    ready_tx: Option<mpsc::Sender<(u64, usize)>>,
    stats: std::sync::Arc<Nv12Stats>,
}

impl Nv12Pipe {
    /// Hand the frame whose GPU copy completed (the previous use of
    /// `frame_slot`) to the writer thread.  The writer reads the staging
    /// mapping in place, so the render thread never copies a frame or waits
    /// on a host buffer pool.
    fn release_finished(&mut self, frame_slot: usize) -> Result<()> {
        let Some((index, read_slot)) = self.in_flight[frame_slot].take() else {
            return Ok(());
        };
        let tx = self
            .ready_tx
            .as_ref()
            .context("NV12 writer already stopped")?;
        self.stats.hand_off(tx, index, read_slot)
    }

    fn acquire_slot(&mut self) -> Result<usize> {
        if let Some(slot) = self.free.pop_front() {
            return Ok(slot);
        }
        let start = Instant::now();
        if let Some(error) = self.stats.error() {
            bail!("NV12 writer failed: {error}");
        }
        let slot = match self.free_rx.recv() {
            Ok(slot) => slot,
            Err(_) => match self.stats.error() {
                Some(error) => bail!("NV12 writer failed: {error}"),
                None => bail!("NV12 writer stopped before returning a readback slot"),
            },
        };
        let waited = start.elapsed().as_nanos() as u64;
        self.stats.slot_blocks.fetch_add(1, Ordering::Relaxed);
        self.stats.slot_wait_ns.fetch_add(waited, Ordering::Relaxed);
        self.stats
            .slot_wait_max_ns
            .fetch_max(waited, Ordering::Relaxed);
        Ok(slot)
    }
}

impl FramePipeline {
    fn pool_size(frame_size: usize) -> usize {
        // One frame is the minimum working set even if it exceeds the target.
        (POOL_TARGET_BYTES / frame_size.max(1)).clamp(1, 32)
    }

    fn new(frame_size: usize) -> Self {
        let pool_size = Self::pool_size(frame_size);
        let mut pool: Vec<Vec<u8>> = (0..pool_size).map(|_| vec![0u8; frame_size]).collect();
        let pool_addrs = pool.iter_mut().map(|b| b.as_mut_ptr() as usize).collect();
        Self {
            pool,
            pool_addrs,
            free_pool: Mutex::new(((0..pool_size).collect(), None)),
            free_cv: Condvar::new(),
            jobq: Mutex::new((VecDeque::new(), false)),
            jobq_cv: Condvar::new(),

            acquire_blocks: AtomicU64::new(0),
            acquire_wait_ns: AtomicU64::new(0),
            acquire_max_ns: AtomicU64::new(0),

            queue_max: AtomicUsize::new(0),

            write: WriteStats::default(),
        }
    }

    fn acquire_buf(&self) -> Result<usize> {
        let mut free = self.free_pool.lock().unwrap();
        let mut wait_start: Option<Instant> = None;
        loop {
            if let Some(error) = &free.1 {
                bail!("failed to write frames to ffmpeg: {error}");
            }
            if let Some(idx) = free.0.pop() {
                if let Some(start) = wait_start {
                    let d = start.elapsed().as_nanos() as u64;
                    self.acquire_blocks.fetch_add(1, Ordering::Relaxed);
                    self.acquire_wait_ns.fetch_add(d, Ordering::Relaxed);
                    self.acquire_max_ns.fetch_max(d, Ordering::Relaxed);
                }
                return Ok(idx);
            }
            wait_start.get_or_insert_with(Instant::now);
            free = self.free_cv.wait(free).unwrap();
        }
    }

    fn release_buf(&self, idx: usize) {
        self.free_pool.lock().unwrap().0.push(idx);
        self.free_cv.notify_one();
    }

    fn write_to(&self, mut output: impl Write) -> std::io::Result<u64> {
        let result: std::io::Result<u64> = (|| {
            let mut busy = 0;
            while let Some(buf) = self.pop_job() {
                busy += self.write.record_write(&mut output, &self.pool[buf])?;
                self.release_buf(buf);
            }
            let start = Instant::now();
            output.flush()?;
            Ok(busy + start.elapsed().as_nanos() as u64)
        })();
        if let Err(error) = &result {
            // Wake a renderer waiting for a buffer when ffmpeg closes its input.
            self.free_pool.lock().unwrap().1 = Some(error.to_string());
            self.free_cv.notify_all();
        }
        result
    }

    fn push_job(&self, idx: usize) {
        let mut jobq = self.jobq.lock().unwrap();
        jobq.0.push_back(idx);
        let queued = jobq.0.len();
        drop(jobq);
        self.queue_max.fetch_max(queued, Ordering::Relaxed);
        self.jobq_cv.notify_one();
    }

    fn push_stop(&self) {
        self.jobq.lock().unwrap().1 = true;
        self.jobq_cv.notify_one();
    }

    fn pop_job(&self) -> Option<usize> {
        let mut jobq = self.jobq.lock().unwrap();
        loop {
            if let Some(idx) = jobq.0.pop_front() {
                return Some(idx);
            }
            if jobq.1 {
                return None;
            }
            jobq = self.jobq_cv.wait(jobq).unwrap();
        }
    }
}

/// Parse an ffmpeg-style bitrate (`8000k`, `8M`, `8000kbps`, or plain bits/s)
fn parse_bitrate_bps(raw: &str) -> Option<f64> {
    let s = raw.trim().to_ascii_lowercase().replace(' ', "");
    if s.is_empty() {
        return None;
    }
    let (num, mult) = if let Some(v) = s.strip_suffix("kbps") {
        (v, 1e3)
    } else if let Some(v) = s.strip_suffix("mbps") {
        (v, 1e6)
    } else if let Some(v) = s.strip_suffix('k') {
        (v, 1e3)
    } else if let Some(v) = s.strip_suffix('m') {
        (v, 1e6)
    } else {
        (s.as_str(), 1.0)
    };
    let num: f64 = num.parse().ok()?;
    if num > 0.0 {
        Some(num * mult)
    } else {
        None
    }
}

pub(crate) fn encoder_qp(config: &RenderConfig, width: u32, height: u32) -> u8 {
    let is_cbr = config.bitrate_control.eq_ignore_ascii_case("CBR");
    if is_cbr {
        if let Some(bps) = parse_bitrate_bps(&config.bitrate) {
            let pixels = width as f64 * height as f64 * config.fps.max(1) as f64;
            let bpp = bps / pixels.max(1.0);
            let qp = 28.0 - 6.0 * (bpp / 0.040).log2();
            return qp.round().clamp(1.0, 51.0) as u8;
        }
        warn!(
            "Invalid CBR bitrate '{}', falling back to QP 28",
            config.bitrate
        );
        return 28;
    }
    let crf = config.bitrate.trim().parse::<f64>().unwrap_or(28.0).round();
    crf.clamp(1.0, 51.0) as u8
}

/// Pure, unit-testable GOP length in frames. Default 2.0 s reproduces today's
/// `fps * 2` exactly for every integer fps >= 1.
pub(crate) fn keyframe_interval_frames(fps: u32, interval_seconds: f64) -> u64 {
    let seconds = if interval_seconds.is_finite() {
        interval_seconds.clamp(1.0, 10.0).round()
    } else {
        crate::multi_gpu::DEFAULT_KEYFRAME_INTERVAL_SECONDS
    };
    (fps as u64).saturating_mul(seconds as u64).max(1)
}

/// Hardware H.264 encoders (NVENC, Vulkan Video, QSV/AMF/DX12) are capped at
/// 4096x4096.  Larger output needs HEVC or AV1.
pub(crate) const H264_MAX_EXTENT: u32 = 4096;

fn av1_ivf_header(width: u32, height: u32, fps: u32, frames: u64) -> [u8; 32] {
    let mut header = [0; 32];
    header[..4].copy_from_slice(b"DKIF");
    header[6..8].copy_from_slice(&32u16.to_le_bytes());
    header[8..12].copy_from_slice(b"AV01");
    header[12..14].copy_from_slice(&(width as u16).to_le_bytes());
    header[14..16].copy_from_slice(&(height as u16).to_le_bytes());
    header[16..20].copy_from_slice(&fps.to_le_bytes());
    header[20..24].copy_from_slice(&1u32.to_le_bytes());
    header[24..28].copy_from_slice(&(frames.min(u32::MAX as u64) as u32).to_le_bytes());
    header
}

pub async fn main() -> Result<()> {
    use crate::ipc::client::*;

    let process_start = Instant::now();

    set_pc_assets_folder(&std::env::args().nth(2).unwrap());

    let mut stdin = std::io::stdin().lock();

    let mut line = String::new();
    stdin.read_line(&mut line)?;
    let mut params: RenderParams = serde_json::from_str(line.trim())?;
    params.multi_gpu_settings = params.multi_gpu_settings.sanitized();
    if params.config.fps == 0 {
        bail!("FPS must be greater than zero");
    }
    let (requested_width, requested_height) = params.config.resolution;
    if requested_width == 0 || requested_height == 0 {
        bail!("Render dimensions must be greater than zero");
    }
    if !params.info.aspect_ratio.is_finite() || params.info.aspect_ratio <= 0.0 {
        bail!("Chart aspect ratio must be finite and greater than zero");
    }

    line.clear();
    stdin.read_line(&mut line)?;
    let output_path: PathBuf = serde_json::from_str(line.trim())?;

    let Some(ffmpeg) = find_ffmpeg()? else {
        bail!("FFmpeg not found")
    };
    info!("Using ffmpeg: {}", ffmpeg);

    let info = &params.info;
    let fps_f64 = params.config.fps as f64;
    let ss = if params.config.disable_loading {
        O
    } else {
        0.1
    };
    let skip = (ss * fps_f64 - 1e-6).ceil().max(0.) as u64;

    let target_aspect = info.aspect_ratio as f64;
    let (mut vw, mut vh) = params.config.resolution;
    let (ow, oh) = (vw, vh);
    let aspect = vw as f64 / vh as f64;
    if (aspect - target_aspect).abs() > 1e-9 {
        if aspect > target_aspect {
            vw = (vh as f64 * target_aspect).round() as u32;
        } else {
            vh = (vw as f64 / target_aspect).round() as u32;
        }
        info!(
            "{}x{} -> {}x{} (target {:.9})",
            ow, oh, vw, vh, target_aspect
        );
    }
    if vw == 0 || vh == 0 {
        bail!("Aspect-ratio adjusted dimensions must be greater than zero");
    }
    let viewport_width = i32::try_from(vw).context("Render width exceeds the viewport limit")?;
    let viewport_height = i32::try_from(vh).context("Render height exceeds the viewport limit")?;
    let frame_size = (vw as usize)
        .checked_mul(vh as usize)
        .and_then(|pixels| pixels.checked_mul(4))
        .filter(|bytes| *bytes <= isize::MAX as usize)
        .context("Render frame size exceeds the addressable buffer size")?;

    // H.264 hardware encoders reject anything above 4096x4096 (NVENC reports
    // "No capable devices found", Vulkan H.264 caps maxCodedExtent at
    // 4096x4096), so an 8K H.264 request can never start encoding.  Switch to
    // HEVC up front instead of letting the encoder fail after spawning.
    if params.config.hardware_accel
        && params.config.encoder != "cpu"
        && params.config.video_codec == "h264"
        && (vw > H264_MAX_EXTENT || vh > H264_MAX_EXTENT)
    {
        params.config.video_codec = "hevc".to_owned();
    }
    let is_crf = params.config.bitrate_control == "CRF";
    let is_cbr = params.config.bitrate_control.eq_ignore_ascii_case("CBR");

    // Start both workers before chart/audio loading. Their process startup,
    // probe and primary scene load then overlap the parent's file/audio work.
    let mut multi = if params.config.multi_gpu {
        crate::multi_gpu::prepare(&params, (vw, vh), skip, &ffmpeg).unwrap_or_else(|error| {
            warn!(
                "Multi-GPU preparation failed; using single GPU: {:#}",
                error
            );
            None
        })
    } else {
        None
    };

    let mut fs = fs::fs_from_file(&params.path)?;
    let font = FontArc::try_from_vec(load_file("font.ttf").await?)?;
    let mut painter = TextPainter::new(font);
    let mut config = params.config.to_config();
    config.mods = Mods::AUTOPLAY;
    config.interactive = false;

    let (chart, ..) = GameScene::load_chart(fs.deref_mut(), info)
        .await
        .with_context(|| tl!("load-chart-failed"))?;
    macro_rules! ld {
            ($path:literal) => {
                AudioClip::new(load_file($path).await?)
                    .with_context(|| tl!("load-sfx-failed", "name" => $path))?
            };
        }
    let music: Result<_> = async { AudioClip::new(fs.load_file(&info.music).await?) }.await;
    let music = music.with_context(|| tl!("load-music-failed"))?;
    let ending = ld!("ending.mp3");
    let track_length = music.length() as f64;
    let sfx_click = ld!("click.ogg");
    let sfx_drag = ld!("drag.ogg");
    let sfx_flick = ld!("flick.ogg");

    let volume_music = std::mem::take(&mut config.volume_music);
    let volume_sfx = std::mem::take(&mut config.volume_sfx);

    let length = track_length - chart.offset.min(0.) as f64 + 1.;
    let video_length = O + length + A + params.config.ending_length;
    let offset = chart.offset.max(0.);

    let render_start_time = Instant::now();
    info!(
        "setup chart + audio load: {:.3}s",
        process_start.elapsed().as_secs_f64()
    );
    let mut phase = render_start_time;
    macro_rules! mark {
        ($name:literal) => {{
            let d = phase.elapsed().as_secs_f64();
            info!("setup {}: {:.3}s", $name, d);
            phase = Instant::now();
            d
        }};
    }

    let frame_count = (video_length * fps_f64).ceil() as u64;
    if let Some(prepared) = multi.as_mut() {
        if !prepared.set_total(frame_count.saturating_sub(skip)) {
            multi = None;
        }
    }

    send(IPCEvent::StartMixing);
    let target_sample_rate = params.config.target_audio;
    let sample_rate = 44100;
    let sample_rate_f64 = sample_rate as f64;
    assert_eq!(sample_rate, ending.sample_rate());
    assert_eq!(sample_rate, sfx_click.sample_rate());
    assert_eq!(sample_rate, sfx_drag.sample_rate());
    assert_eq!(sample_rate, sfx_flick.sample_rate());

    let frame_duration = 1.0 / fps_f64;
    let audio_delay = params.config.audio_delay_frames as f64 * frame_duration;

    let audio_buffer_length = video_length + audio_delay.abs();
    let mut output = vec![0.0_f32; (audio_buffer_length * sample_rate_f64).ceil() as usize * 2];

    let ss_samples = (ss * sample_rate_f64).round() as usize * 2;

    if volume_music != 0.0 {
        let start_time = Instant::now();
        let original_pos = O - chart.offset.min(0.) as f64;
        let pos = original_pos + audio_delay;

        let start_index = (pos * sample_rate_f64).round() as usize * 2;
        let ratio = 1.0 / sample_rate_f64;

        if start_index >= output.len() {
            warn!(
                "Music start position {} exceeds output buffer length {}",
                start_index,
                output.len()
            );
        } else {
            let output_ptr = output.as_mut_ptr();
            let max_i = (output.len() - start_index) / 2;
            let effective_count = ((music.length() as f64 * sample_rate_f64) as usize).min(max_i);
            let mut time = 0.0_f64;
            for i in 0..effective_count {
                let frame = music.sample(time as f32).unwrap_or_default();
                let left = frame.0 * volume_music;
                let right = frame.1 * volume_music;

                unsafe {
                    let idx = start_index + i * 2;
                    *output_ptr.add(idx) += left;
                    *output_ptr.add(idx + 1) += right;
                }
                time += ratio;
            }
        }
        info!("music Time:{:?}", start_time.elapsed());
    }

    let mut place = |pos: f64, clip: &AudioClip, volume: f32| {
        let position = (pos * sample_rate_f64).round() as usize * 2;
        if position >= output.len() {
            return 0;
        }
        let len = clip.frame_count();
        let output_len = output.len() - position;
        let valid_frames = (output_len / 2).min(len);

        let output_ptr = unsafe { output.as_mut_ptr().add(position) };
        let frames_ptr = clip.frames().as_ptr();

        for i in 0..valid_frames {
            unsafe {
                let sample = (*frames_ptr.add(i)).0 * volume;
                *output_ptr.add(i * 2) += sample;
                *output_ptr.add(i * 2 + 1) += sample;
            }
        }
        valid_frames
    };

    if volume_sfx != 0.0 {
        let start_time = Instant::now();

        let offset_f64 = offset as f64;
        let o_offset = O + offset_f64 + audio_delay;

        let sfx_lut = [
            &sfx_click as *const _,
            &sfx_drag as *const _,
            &sfx_click as *const _,
            &sfx_flick as *const _,
        ];

        unsafe {
            let lines_ptr = chart.lines.as_ptr();
            let lines_len = chart.lines.len();

            for i in 0..lines_len {
                let line = &*lines_ptr.add(i);
                let notes_ptr = line.notes.as_ptr();
                let notes_len = line.notes.len();
                for j in 0..notes_len {
                    let note = &*notes_ptr.add(j);
                    if !note.fake {
                        let sfx = &*sfx_lut[note.kind.order() as usize];
                        let time = o_offset + note.time as f64;
                        place(time, sfx, volume_sfx);
                    }
                }
            }
        }

        info!("sfx Time:{:?}", start_time.elapsed());
    }

    let mut pos = O + length + A + audio_delay;
    info!("Ending music start: {:.6}s", pos);

    while params.config.ending_length > 0.1 && place(pos, &ending, volume_music) != 0 {
        pos += ending.frame_count() as f64 / sample_rate_f64;
    }
    let mixing_s = mark!("mixing");

    let audio_bit = params.config.audio_bit;
    let audio_format = params.config.audio_format.to_lowercase();

    if let Some(bit) = audio_bit {
        if ![16, 24, 32].contains(&bit) {
            bail!(
                "Invalid audio bit depth: {}. Supported values are 16, 24, 32.",
                bit
            );
        }
        if audio_format != "wav" {
            return Err(anyhow::anyhow!(
                "PCM audio bit depth requires WAV format, but {} was specified",
                audio_format
            ));
        }
    }

    let (audio_mux_args, output_format) = if let Some(bit) = audio_bit {
        // ffmpeg only ships pcm_f32le among floating-point PCM encoders; 16/24-bit
        // depth uses the signed integer encoders.
        let codec = match bit {
            16 => "pcm_s16le",
            24 => "pcm_s24le",
            32 => "pcm_f32le",
            other => bail!("Unsupported PCM bit depth: {other}"),
        };
        (format!("-c:a {codec}"), "wav".to_string())
    } else {
        match audio_format.as_str() {
            "flac" => (
                "-c:a flac -sample_fmt s32 -bits_per_raw_sample 24 -strict -2".to_string(),
                "flac".to_string(),
            ),
            "mp3" => ("-c:a libmp3lame".to_string(), "mp3".to_string()),
            "aac" => ("-c:a aac".to_string(), "mp4".to_string()),
            "opus" => ("-c:a libopus".to_string(), "opus".to_string()),
            "wav" => ("-c:a pcm_s16le".to_string(), "wav".to_string()),
            other => bail!(
                "Unsupported audio format: {}. Supported formats are: flac, mp3, aac, opus, wav",
                other
            ),
        }
    };

    let args_str = if target_sample_rate != sample_rate {
        let resample_filter = format!(
            "aresample=resampler=soxr:precision=33:osr={}:dither_method=triangular",
            target_sample_rate
        );
        format!(
            "-y -f f32le -ar {} -ac 2 -i - -af {} {} -f {}",
            sample_rate, resample_filter, audio_mux_args, output_format
        )
    } else {
        format!(
            "-y -f f32le -ar {} -ac 2 -i - {} -f {}",
            sample_rate, audio_mux_args, output_format
        )
    };

    let audio_suffix = format!(".{output_format}");
    let audio_output_file = NamedTempFile::with_suffix(&audio_suffix)?;
    let mut proc = cmd_hidden(&ffmpeg)
        .args(args_str.split_whitespace())
        .arg(audio_output_file.path())
        .arg("-loglevel")
        .arg("warning")
        .stdin(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .with_context(|| tl!("run-ffmpeg-failed"))?;
    let audio_stderr = drain_stderr(proc.stderr.take().unwrap());
    let audio_input = proc.stdin.take().context("missing audio ffmpeg stdin")?;
    // Keep audio encoding off the main thread so multi-GPU preflight and
    // rendering can run while FFmpeg encodes the audio track. The single-GPU
    // path joins this before it starts its own mux; multi-GPU joins it before
    // remuxing the finished segments.
    let audio_job = std::thread::Builder::new()
        .name("audio-encode".to_owned())
        .spawn(move || -> Result<()> {
            let mut writer = audio_input;
            let mut buf: Vec<u8> = Vec::with_capacity(1 << 16);
            for sample in output.into_iter().skip(ss_samples) {
                buf.extend_from_slice(&sample.to_le_bytes());
                if buf.len() >= 1 << 15 {
                    writer.write_all(&buf)?;
                    buf.clear();
                }
            }
            if !buf.is_empty() {
                writer.write_all(&buf)?;
            }
            drop(writer);
            let audio_status = proc.wait()?;
            if let Ok(text) = audio_stderr.join() {
                if !text.trim().is_empty() {
                    warn!("[ffmpeg:audio]\n{}", text);
                }
            }
            if !audio_status.success() {
                bail!("audio encoding failed: {audio_status}");
            }
            Ok(())
        })
        .context("failed to spawn audio encode thread")?;
    let mut audio_job = Some(audio_job);
    let mut finish_audio = || -> Result<()> {
        if let Some(job) = audio_job.take() {
            match job.join() {
                Ok(result) => result?,
                Err(_) => bail!("audio encode thread panicked"),
            }
        }
        Ok(())
    };

    let qp = encoder_qp(&params.config, vw, vh);
    if let Some(prepared) = multi.take() {
        match prepared.run(&output_path, audio_output_file.path(), &mut finish_audio) {
            Ok(()) => {
                let end_to_end = process_start.elapsed().as_secs_f64();
                info!(
                    "Render Time: {:.2?} | End-to-End Time: {:.2}s",
                    render_start_time.elapsed(),
                    end_to_end
                );
                send(IPCEvent::Done(end_to_end));
                return Ok(());
            }
            Err(error) => {
                warn!(
                    "Multi-GPU rendering failed; restarting on a single GPU: {:#}",
                    error
                );
            }
        }
    }
    finish_audio()?;
    let audio_s = mark!("audio encode + resample");
    // Reuse the AV1 session used by preview instead of depending on ffmpeg's
    // Vulkan AV1 implementation, which can emit invalid frame headers.
    let want_vulkan_av1 = params.config.video_codec == "av1" && params.config.encoder == "vulkan";
    let want_vulkan_hevc = params.config.video_codec == "hevc"
        && matches!(params.config.encoder.as_str(), "auto" | "vulkan");
    let requested_vulkan_video = params.config.hardware_accel
        && (want_vulkan_av1
            || want_vulkan_hevc
            || (params.config.video_codec == "h264"
                && matches!(params.config.encoder.as_str(), "auto" | "vulkan")));
    let even_dims = vw % 2 == 0 && vh % 2 == 0;
    let mut want_vulkan_video = requested_vulkan_video && even_dims;
    if requested_vulkan_video && !even_dims {
        warn!("Vulkan Video requires even frame dimensions; falling back to FFmpeg");
    }
    let yuv_count = if !even_dims {
        0
    } else if want_vulkan_video && want_vulkan_av1 {
        1
    } else {
        2
    };
    let yuvs = match (0..yuv_count)
        .map(|_| YuvTarget::new(vw, vh))
        .collect::<Result<Vec<_>>>()
    {
        Ok(yuvs) => yuvs,
        Err(error) => {
            warn!(
                "YUV target initialization failed; falling back to FFmpeg RGBA input: {:#}",
                error
            );
            want_vulkan_video = false;
            Vec::new()
        }
    };
    let mut video_context = if want_vulkan_video {
        if want_vulkan_av1 {
            crate::vulkan_video::VideoContext::new_av1(vw, vh, qp, 16)
        } else if want_vulkan_hevc {
            crate::vulkan_video::VideoContext::new_hevc(vw, vh, qp, 16)
        } else {
            crate::vulkan_video::VideoContext::new(vw, vh, qp, 16)
        }
    } else {
        None
    };
    let vulkan_video = video_context.is_some();
    let vulkan_av1 = vulkan_video && want_vulkan_av1;
    let vulkan_hevc = vulkan_video && want_vulkan_hevc;
    let vulkan_codec = if vulkan_av1 {
        "AV1"
    } else if vulkan_hevc {
        "H.265"
    } else {
        "H.264"
    };
    if vulkan_av1 && is_cbr {
        let bitrate = parse_bitrate_bps(&params.config.bitrate)
            .filter(|bps| bps.is_finite() && *bps >= 1.0 && *bps <= u64::MAX as f64)
            .context("Invalid Vulkan AV1 CBR bitrate")? as u64;
        let gop = keyframe_interval_frames(
            params.config.fps,
            params.multi_gpu_settings.keyframe_interval_seconds,
        )
        .min(u32::MAX as u64) as u32;
        if !video_context
            .as_mut()
            .unwrap()
            .enable_av1_cbr(bitrate, params.config.fps, gop)
        {
            bail!("The Vulkan AV1 device does not support the requested CBR bitrate");
        }
    }
    if want_vulkan_video && !vulkan_video {
        warn!("Rust Vulkan encoder unavailable; falling back to the ffmpeg encoder");
    }
    info!(
        "Vulkan Video {}: {} ({} source images, {}x{}, qp={})",
        vulkan_codec,
        if vulkan_video { "enabled" } else { "disabled" },
        video_context
            .as_ref()
            .map(|context| context.source_count())
            .unwrap_or(0),
        vw,
        vh,
        qp
    );
    if want_vulkan_video {
        if vulkan_av1 && is_cbr {
            info!("Vulkan AV1 native CBR target: {}", params.config.bitrate);
        } else if is_cbr {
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
    }

    let rgba_frame_bytes = frame_size as u64;
    let nv12_frame_bytes = vw as u64 * vh as u64 * 3 / 2;
    // Vulkan H.264/HEVC encode straight from offscreen frames and need the
    // same double-buffered YUV/MSAA targets as the ffmpeg NV12 readback path.
    let vulkan_offscreen = vulkan_video && !vulkan_av1 && even_dims;
    let nv12_readback_slots = ((96u64 << 20) / nv12_frame_bytes.max(1)).clamp(8, 24) as usize;
    let mut ffmpeg_nv12 = if !vulkan_video && yuvs.len() == 2 {
        match crate::vulkan_readback::Nv12Readback::new(vw, vh, nv12_readback_slots) {
            Some(readback) => {
                info!(
                    "ffmpeg NV12: Vulkan async readback, {} slots, {:.2} MB/frame",
                    readback.slot_count(),
                    readback.frame_size() as f64 / 1048576.0
                );
                Some(readback)
            }
            None => {
                warn!("ffmpeg NV12: readback ring creation failed, falling back to RGBA readback");
                None
            }
        }
    } else {
        None
    };
    let nv12_mode = ffmpeg_nv12.is_some();
    let offscreen_frames = nv12_mode || vulkan_offscreen;
    let mst_count = if offscreen_frames { 2 } else { 1 };
    let msts: Vec<Rc<MSRenderTarget>> = (0..mst_count)
        .map(|_| Rc::new(MSRenderTarget::new((vw, vh), config.sample_count)))
        .collect();
    let mst_slot = Rc::new(Cell::new(0usize));
    let my_time = Rc::new(Cell::new(0.0_f64));
    let tm = TimeManager::manual(Box::new({
        let my_time = Rc::clone(&my_time);
        move || my_time.get()
    }));
    if offscreen_frames && !crate::vulkan_readback::enable_offscreen_video() {
        bail!("failed to enable the Vulkan offscreen video mode");
    }
    mark!("offscreen/readback setup");
    let player = build_player(&params.config).await?;
    let mut main = Main::new(
        Box::new(
            LoadingScene::new(
                GameMode::Normal,
                params.info,
                config,
                fs,
                Some(player),
                None,
                None,
            )
            .await?,
        ),
        tm,
        {
            let msts = Rc::new(msts.clone());
            let mst_slot = Rc::clone(&mst_slot);
            move || Some(msts[mst_slot.get()].input())
        },
    )
    .await?;
    main.top_level = false;
    main.viewport = Some((0, 0, viewport_width, viewport_height));

    my_time.set(0.);
    main.update()?;
    mark!("player + scene load");

    const O: f64 = LoadingScene::TOTAL_TIME as f64 + GameScene::BEFORE_TIME as f64;
    const A: f64 = 1.0;

    let fps = params.config.fps;
    // Shared GOP length in frames for the built-in Vulkan Video encoder.
    // FFmpeg-backed single-GPU encoders keep their own default GOP; multi-GPU
    // workers get the same effective interval via WorkerInit.
    let keyframe_interval =
        keyframe_interval_frames(fps, params.multi_gpu_settings.keyframe_interval_seconds);
    let out_frames = frame_count.saturating_sub(skip);
    send(IPCEvent::StartRender(out_frames));

    let mut hw_detected = EncoderAvailability::default();
    if params.config.hardware_accel && params.config.encoder != "cpu" && !vulkan_video {
        let nv = hw_detect::detect_nvidia();
        let qsv = hw_detect::detect_intel_qsv();
        let amf = hw_detect::detect_amd();
        let vk = hw_detect::detect_vulkan();
        let codec = params.config.video_codec.as_str();
        for (i, c) in ["h264", "hevc", "av1"].iter().enumerate() {
            let on = i == 0 || codec == *c;
            hw_detected.set(V_NV[i], on && nv);
            hw_detected.set(V_QSV[i], on && qsv);
            hw_detected.set(V_AMF[i], on && amf);
            hw_detected.set(V_VK[i], on && vk);
        }
    }

    let mut encoder_availability = EncoderAvailability::default();
    let mut hw_errors: Vec<String> = Vec::new();

    let codec_idx = codec_index(&params.config.video_codec);
    let vendor_groups = [V_NV, V_QSV, V_AMF, V_VK];
    let vendor_order: &[usize] = if vulkan_video {
        &[]
    } else {
        match params.config.encoder.as_str() {
            "cpu" => &[],
            "amf" => &[2, 0, 1, 3],
            "qsv" => &[1, 0, 2, 3],
            "vulkan" => &[3, 0, 1, 2],
            _ => &[0, 1, 2, 3],
        }
    };
    for &gi in vendor_order {
        let group = vendor_groups[gi];
        if !hw_detected.get(group[0]) {
            continue;
        }
        let handles: Vec<_> = group
            .iter()
            .map(|&name| {
                let ff = ffmpeg.clone();
                std::thread::spawn(move || {
                    let (ok, err) = probe_encoder(Path::new(&ff), name, None)
                        .unwrap_or_else(|e| (false, format!("test error: {e}")));
                    (name, ok, err)
                })
            })
            .collect();
        let mut ok_for_codec = false;
        for handle in handles {
            match handle.join() {
                Ok((name, ok, err)) => {
                    ok_for_codec |= ok && name == group[codec_idx];
                    encoder_availability.set(name, ok);
                    if !ok {
                        hw_errors.push(format!("{} test failed:\n{}", name, err.trim()));
                    }
                }
                Err(_) => hw_errors.push("encoder probe thread panicked".to_owned()),
            }
        }
        if ok_for_codec {
            break;
        }
    }

    let software_names: &[&str] = match params.config.video_codec.as_str() {
        "hevc" => &["libx265"],
        "av1" => &["libsvtav1", "libaom-av1"],
        _ => &["libx264"],
    };
    for &name in software_names.iter().filter(|_| !vulkan_video) {
        match probe_encoder(Path::new(&ffmpeg), name, None) {
            Ok((ok, err)) => {
                encoder_availability.set(name, ok);
                if !ok {
                    hw_errors.push(format!("{} test failed:\n{}", name, err.trim()));
                }
            }
            Err(error) => {
                hw_errors.push(format!("{} test failed to run: {}", name, error));
            }
        }
    }

    let encoder_type = params.config.encoder.as_str();
    let codec_vendors = [
        V_NV[codec_idx],
        V_QSV[codec_idx],
        V_AMF[codec_idx],
        V_VK[codec_idx],
    ];
    let any_vendor_hw = codec_vendors.iter().any(|n| encoder_availability.get(n));

    let want_dx = params.config.hardware_accel
        && !vulkan_video
        && match encoder_type {
            "dx12" => true,
            "auto" => !any_vendor_hw,
            _ => false,
        };
    const DX12_H264: DxEncoder = DxEncoder {
        name: "h264_d3d12va",
        hw: "d3d12va",
        pix: "d3d12",
    };
    const DX12_HEVC: DxEncoder = DxEncoder {
        name: "hevc_d3d12va",
        hw: "d3d12va",
        pix: "d3d12",
    };
    const DX12_AV1: DxEncoder = DxEncoder {
        name: "av1_d3d12va",
        hw: "d3d12va",
        pix: "d3d12",
    };
    let dx_default = match codec_idx {
        1 => DX12_HEVC,
        2 => DX12_AV1,
        _ => DX12_H264,
    };
    let mut dx_selected: Option<DxEncoder> = None;
    let mut dx_codec_switched: Option<&str> = None;
    if want_dx {
        let tried = format!("{}/{}", dx_default.name, dx_default.hw);
        if probe_dx(Path::new(&ffmpeg), dx_default) {
            info!(
                "  DX upload path: probe OK -> {} ({} default device, -pix_fmt {}, -bf 0)",
                dx_default.name, dx_default.hw, dx_default.pix
            );
            dx_selected = Some(dx_default);
        } else {
            for (codec, enc) in [("hevc", DX12_HEVC), ("h264", DX12_H264), ("av1", DX12_AV1)] {
                if codec_index(codec) == codec_idx {
                    continue;
                }
                if probe_dx(Path::new(&ffmpeg), enc) {
                    info!(
                        "  DX upload path: {} unavailable ({}), switching codec to {} via {}",
                        params.config.video_codec,
                        tried,
                        codec.to_uppercase(),
                        enc.name
                    );
                    dx_selected = Some(enc);
                    dx_codec_switched = Some(codec);
                    break;
                }
            }
        }
        if dx_selected.is_none() {
            warn!(
                "  DX upload path: all probes failed ({}), falling back to other encoders",
                tried
            );
        }
        if let Some(codec) = dx_codec_switched {
            warn!(
                "  Note: this ffmpeg build has no DX12 encoder for {}, the output will be {}",
                params.config.video_codec,
                codec.to_uppercase()
            );
        }
    }
    let ffmpeg_candidate = vendor_order
        .iter()
        .map(|&i| vendor_groups[i][codec_idx])
        .chain(software_names.iter().copied())
        .find(|name| encoder_availability.get(name));

    let dx_selected = match encoder_type {
        "dx12" => dx_selected,
        _ => dx_selected.filter(|_| {
            matches!(
                ffmpeg_candidate,
                None | Some("libx264" | "libx265" | "libaom-av1")
            )
        }),
    };
    let ffmpeg_encoder = if vulkan_video {
        "copy"
    } else {
        dx_selected
            .map(|encoder| encoder.name)
            .or(ffmpeg_candidate)
            .with_context(|| {
                format!(
                    "FFmpeg has no usable encoder for {}.\n{}",
                    params.config.video_codec,
                    hw_errors.join("\n")
                )
            })?
    };

    if vulkan_video {
        info!("  (encoder probing skipped: the built-in Vulkan Video encoder produces the stream)");
    }
    info!(
        "=== Encoder Selection ===\nVideo codec: {}\nUser preference: {}\n--- Encoder Availability ---\n{}{}",
        params.config.video_codec,
        params.config.encoder,
        ENCODER_NAMES
            .iter()
            .map(|n| format!("  {n}: {}\n", encoder_availability.get(n)))
            .collect::<String>(),
        if !params.config.hardware_accel {
            "  (hardware acceleration is off: hardware encoders were not probed)"
        } else if params.config.encoder == "cpu" {
            "  (cpu preference: hardware encoders were not probed)"
        } else {
            ""
        }
    );
    if !hw_errors.is_empty() {
        info!("  --- Encoder Errors ---");
        for error in &hw_errors {
            info!("    {}", error);
        }
    }
    if vulkan_video {
        info!(
            "  Selected encoder: Vulkan Video {} (built-in; ffmpeg remuxes with -c:v copy)",
            vulkan_codec
        );
    } else {
        info!("  Selected encoder: {}", ffmpeg_encoder);
    }
    let probe_s = mark!("encoder probe");
    if ffmpeg_encoder == "libsvtav1"
        && encoder_type == "auto"
        && [V_NV[2], V_QSV[2], V_AMF[2], V_VK[2]]
            .iter()
            .any(|n| encoder_availability.get(n))
    {
        info!(
            "  Note: AV1 uses the CPU encoder (SVT-AV1) because hardware AV1 quality is clearly weaker."
        );
        info!("  Note: it is much slower. Select the NVENC or AMF encoder explicitly if you want speed.");
    }
    info!("=========================");

    let encoder_kind = EncoderKind::of(ffmpeg_encoder);
    let is_vulkan_encoder = encoder_kind == EncoderKind::Vulkan;
    let is_hw_encoder = matches!(
        encoder_kind,
        EncoderKind::Nvenc | EncoderKind::Qsv | EncoderKind::Amf | EncoderKind::Dx12
    );

    let ffmpeg_preset = match encoder_kind {
        EncoderKind::Amf => "-quality",
        EncoderKind::Vulkan => "-preset",
        EncoderKind::Dx12 => "",
        EncoderKind::Software if ffmpeg_encoder == "libaom-av1" => "-cpu-used",
        _ => "-preset",
    };

    fn speed_rank(word: &str) -> u32 {
        match word {
            "ultrafast" | "veryfast" => 0,
            "faster" => 1,
            "fast" => 2,
            "medium" => 3,
            "slow" => 4,
            "slower" => 5,
            "veryslow" => 6,
            _ => 3,
        }
    }

    let preset_words: Vec<&str> = params.config.ffmpeg_preset.split_whitespace().collect();
    let preset0 = preset_words.first().copied().unwrap_or("medium");
    let rank = speed_rank(preset0);
    let speed_table = |t: [&'static str; 7]| t[rank as usize].to_string();
    let ffmpeg_preset_name: String = match encoder_kind {
        EncoderKind::Nvenc => match preset_words.get(1) {
            Some(w)
                if w.len() >= 2
                    && w.starts_with('p')
                    && w[1..].chars().all(|c| c.is_ascii_digit()) =>
            {
                (*w).to_string()
            }
            Some(w) => format!("p{}", speed_rank(w) + 1),
            None => format!("p{}", rank + 1),
        },
        EncoderKind::Qsv => preset0.to_string(),
        EncoderKind::Amf => match preset_words.get(2) {
            Some(w) => (*w).to_string(),
            None => match rank {
                0..=2 => "speed",
                3 | 4 => "balanced",
                _ => "quality",
            }
            .to_string(),
        },
        EncoderKind::Vulkan => preset_words
            .first()
            .copied()
            .unwrap_or("default")
            .to_string(),
        EncoderKind::Dx12 => String::new(),
        EncoderKind::Software if ffmpeg_encoder == "libsvtav1" => {
            speed_table(["12", "12", "10", "8", "6", "4", "2"])
        }
        EncoderKind::Software if ffmpeg_encoder == "libaom-av1" => {
            speed_table(["8", "8", "7", "6", "5", "4", "3"])
        }
        EncoderKind::Software => preset0.to_string(),
    };

    if vulkan_video {
        info!("  Speed preset: (built-in Vulkan Video encoder; the ffmpeg preset is not used)");
    } else if is_vulkan_encoder {
        info!("  Speed preset: (vulkan encoder takes no preset, ignoring the configured one)");
    } else if encoder_kind == EncoderKind::Dx12 {
        info!("  Speed preset: (DX12 encoder takes no preset, ignoring the configured one)");
    } else {
        info!("  Speed preset: {} {}", ffmpeg_preset, ffmpeg_preset_name);
    }

    let bitrate_control = if is_crf {
        match encoder_kind {
            EncoderKind::Nvenc => "-cq",
            EncoderKind::Qsv => "-q",
            EncoderKind::Amf => "-qp_p",
            EncoderKind::Vulkan => "-qp",
            EncoderKind::Dx12 => "-qp",
            EncoderKind::Software => "-crf",
        }
    } else {
        "-b:v"
    };

    if params.config.hardware_accel && encoder_type != "cpu" {
        let dx_ok = dx_selected.is_some();
        let supported = |idx: usize| {
            [V_NV[idx], V_QSV[idx], V_AMF[idx], V_VK[idx]]
                .iter()
                .any(|n| encoder_availability.get(n))
                || dx_ok
        };

        // The built-in Vulkan Video encoder is the hardware encoder here; the
        // ffmpeg probes above were skipped on purpose, so do not treat their
        // empty result as "no hardware acceleration".
        let codec_unsupported = !vulkan_video
            && match params.config.video_codec.as_str() {
                "h264" => !supported(0),
                "hevc" => !supported(1),
                "av1" => !supported(2),
                _ => false,
            };

        if codec_unsupported {
            let yesno = |b: bool| if b { "SUCCESS" } else { "FAILED" };
            let mut msg = format!("{}\n", tl!("no-hwacc"));

            let _ = write!(
                msg,
                "Hardware detection summary:\n\
             - NVIDIA: {}\n\
             - Intel Quick Sync: {}\n\
             - AMD AMF: {}\n\
             - Vulkan: {}\n\n",
                hw_detected.get("h264_nvenc"),
                hw_detected.get("h264_qsv"),
                hw_detected.get("h264_amf"),
                hw_detected.get("h264_vulkan"),
            );

            msg += "Encoder test results:\n";
            for name in ENCODER_NAMES {
                let _ = writeln!(msg, "- {}: {}", name, yesno(encoder_availability.get(name)));
            }
            msg.push('\n');

            if hw_errors.is_empty() {
                msg += "No hardware encoders were tested (all detection failed).\n\n";
            } else {
                msg += "Detailed error logs:\n";
                for (i, error) in hw_errors.iter().enumerate() {
                    let _ = writeln!(msg, "{}. {}", i + 1, error);
                }
                msg.push('\n');
            }

            bail!(msg);
        }
    }

    if vulkan_video {
        info!("Readback: none (Vulkan encoder reads GPU NV12 directly)");
    } else if nv12_mode {
        info!(
            "Readback: Vulkan NV12 {:.2} MB/frame, async ring (no per-frame fence wait)",
            nv12_frame_bytes as f64 / 1048576.
        );
    } else {
        info!(
            "Readback: RGBA {:.2} MB/frame, one transfer per frame",
            (vw as f64 * vh as f64 * 4.) / 1048576.
        );
    }

    // Tag the rawvideo frames as BT.709 limited range.  The YUV conversion in
    // `YuvTarget` always uses BT.709 coefficients regardless of resolution, so
    // this is the only correct tag (including for SD sizes, where tagging
    // SMPTE 170M would make ffmpeg/players decode with a BT.601 matrix that
    // does not match the samples).
    // These are input options so ffmpeg attaches them to the decoded frames
    // and the encoder inherits the colour metadata.  Passing them as output
    // options instead makes ffmpeg auto-insert an auto_scale swscale pass
    // (YUV -> RGB -> YUV) for every frame because the raw frames are
    // untagged, which hides encoder speedups behind a CPU colour conversion.
    let color_args = "-colorspace bt709 -color_primaries bt709 -color_trc bt709 -color_range tv ";
    let mut input_args = String::new();
    if vulkan_video {
        let input_format = if vulkan_av1 {
            "ivf"
        } else if vulkan_hevc {
            "hevc"
        } else {
            "h264"
        };
        write!(&mut input_args, "-f {input_format} -r {fps} -i - -i")?;
    } else {
        let pix = if nv12_mode { "nv12" } else { "rgba" };
        let raw_frame_bytes = if nv12_mode {
            nv12_frame_bytes
        } else {
            rgba_frame_bytes
        };
        let queue_budget = if params.config.ffmpeg_thread {
            128u64 << 20
        } else {
            64u64 << 20
        };
        let queue_frames = (queue_budget / raw_frame_bytes.max(1)).clamp(8, 64);
        write!(
            &mut input_args,
            "{color_args}-f rawvideo -c:v rawvideo -thread_queue_size {queue_frames} -s {vw}x{vh} -r {fps} -pix_fmt {pix} -i - -i"
        )?;
    }

    // FLAC and Opus only mux into MP4, not MOV.
    let video = if audio_format == "flac" && params.config.video {
        warn!("FLAC audio is not supported in MOV; muxing into MP4 instead");
        "mp4"
    } else if audio_format == "opus" && params.config.video {
        warn!("Opus audio is not supported in MOV; muxing into MP4 instead");
        "mp4"
    } else if params.config.video {
        "mov"
    } else {
        "mp4"
    };

    let null_sink = std::env::var_os("PHITK_NULL_SINK").is_some();
    let video_mux = if null_sink { "null" } else { video };

    let dx = dx_selected;
    let vf_arg = if nv12_mode {
        // The pipe already carries NV12.  Only the GPU-upload encoders need a
        // filter; software encoders negotiate NV12 directly.
        if dx.is_some() || is_vulkan_encoder {
            "-vf hwupload".to_owned()
        } else {
            String::new()
        }
    } else if dx.is_some() || is_vulkan_encoder {
        "-vf format=nv12,hwupload".to_owned()
    } else if is_hw_encoder {
        "-vf format=nv12".to_owned()
    } else {
        "-vf format=yuv420p".to_owned()
    };

    let mut out_extra = vf_arg;
    if ffmpeg_encoder == "libaom-av1" {
        out_extra.push_str(" -row-mt 1");
    }
    if let Some(enc) = &dx {
        out_extra.push_str(&format!(" -pix_fmt {}", enc.pix));
        out_extra.push_str(" -bf 0");
        // D3D12VA encoders take -rc_mode/-qp; -crf and -preset are ignored.
        out_extra.push_str(if is_crf {
            " -rc_mode CQP"
        } else {
            " -rc_mode CBR"
        });
    }

    let av1_quality_extra: &str = match ffmpeg_encoder {
        "libsvtav1" => " -svtav1-params tune=0:enable-tf=1:aq-mode=2",

        // Not using it for now because it's too slow
        "libaom-av1" => {
            if is_crf {
                " -b:v 0 -aq-mode 1 -enable-restoration 1 -lag-in-frames 35"
            } else {
                " -aq-mode 1 -enable-restoration 1 -lag-in-frames 35"
            }
        }
        "av1_amf" => " -bf 2",
        _ => "",
    };
    out_extra.push_str(av1_quality_extra);
    if !av1_quality_extra.is_empty() {
        info!("  AV1 quality:{}", av1_quality_extra);
        if rank <= 3 {
            info!("  Note: for the best AV1 quality pick the VerySlow speed preset (SVT-AV1 preset 2)");
        }
    }
    // 8-bit encoders (including av1_nvenc fed NV12 from the readback ring)
    // stay 8-bit so ffmpeg never inserts a CPU swscale for 10-bit output.
    if dx.is_none() && matches!(ffmpeg_encoder, "libsvtav1" | "libaom-av1") {
        out_extra.push_str(" -pix_fmt yuv420p10le");
    }
    // Keep NVENC's internal queue deeper than ffmpeg's default of 4 so a
    // short stall in the pipe does not leave the encoder waiting for input.
    let nvenc_args = if encoder_kind == EncoderKind::Nvenc {
        "-async_depth 8"
    } else {
        ""
    };
    let dx_quality: Option<String> = dx.as_ref().map(|_| {
        if is_crf {
            encoder_qp(&params.config, vw, vh).to_string()
        } else {
            params.config.bitrate.clone()
        }
    });
    let bitrate_arg: &str = dx_quality
        .as_deref()
        .unwrap_or(params.config.bitrate.as_str());
    let args2 = if null_sink {
        "-c:v rawvideo -map 0:v:0 -f null".to_string()
    } else if vulkan_video {
        let duration = out_frames as f64 / fps.max(1) as f64;
        let tag = if vulkan_hevc { " -tag:v hev1" } else { "" };
        format!(
            "-c:a copy -c:v copy{tag} -map 0:v:0 -map 1:a:0 -t {duration:.6} -f {}",
            video_mux,
        )
    } else if is_vulkan_encoder {
        // Vulkan encoders use -quality rather than the software/NVENC -preset.
        format!(
            "-c:a copy -c:v {} {} {} -map 0:v:0 -map 1:a:0 -shortest {} -async_depth 4 -f {}",
            ffmpeg_encoder, bitrate_control, bitrate_arg, out_extra, video_mux,
        )
    } else {
        format!(
            "-c:a copy -c:v {} {} {} {} {} {} -map 0:v:0 -map 1:a:0 -shortest {} -f {}",
            ffmpeg_encoder,
            bitrate_control,
            bitrate_arg,
            ffmpeg_preset,
            ffmpeg_preset_name,
            out_extra,
            nvenc_args,
            video_mux,
        )
    };

    let ffmpeg_frames = std::sync::Arc::new(AtomicU64::new(0));
    info!("ffmpeg video args: {}", args2);
    let mut proc = {
        let mut cmd = cmd_hidden(&ffmpeg);
        cmd.arg("-y");
        cmd.args(["-progress", "pipe:2", "-nostats"]);
        if is_vulkan_encoder && !vulkan_video {
            cmd.arg("-init_hw_device")
                .arg("vulkan=vk")
                .arg("-filter_hw_device")
                .arg("vk");
        } else if let Some(enc) = dx.as_ref().filter(|_| !vulkan_video) {
            cmd.arg("-init_hw_device")
                .arg(format!("{}={}", enc.hw, DX_DEVICE))
                .arg("-filter_hw_device")
                .arg(DX_DEVICE);
        }
        cmd.args(input_args.split_whitespace())
            .arg(audio_output_file.path())
            .args(args2.split_whitespace())
            .arg(output_path)
            .arg("-loglevel")
            .arg("error")
            .stdin(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .with_context(|| tl!("run-ffmpeg-failed"))?
    };

    let video_stderr =
        drain_stderr_with_progress(proc.stderr.take().unwrap(), ffmpeg_frames.clone());

    let mut ffmpeg_stdin = Some(proc.stdin.take().unwrap());
    let vulkan_transport_failed = std::sync::Arc::new(AtomicBool::new(false));

    let (mut vulkan_pipe, pipeline, writer, encoder_thread, mut nv12_pipe) = if let Some(context) =
        video_context.take()
    {
        let nv12_raw = (0..context.source_count())
            .map(|slot| context.nv12_raw(slot))
            .collect::<Vec<_>>();
        let copy_signals = (0..context.source_count())
            .map(|slot| context.copy_semaphore_raw(slot))
            .collect::<Vec<_>>();

        let slot_count = nv12_raw.len();
        let (job_tx, job_rx) = mpsc::channel::<(u64, usize)>();
        let (result_tx, result_rx) = mpsc::channel::<(u64, Option<Vec<u8>>)>();
        let (free_tx, free_rx) = mpsc::channel::<usize>();
        let context = SendVideoContext(context);
        let encoder_failed = std::sync::Arc::clone(&vulkan_transport_failed);

        let encoder_thread = std::thread::Builder::new()
            .name("vulkan-encode".to_owned())
            .spawn(move || {
                let mut context = context.0;
                for (index, slot) in job_rx {
                    if encoder_failed.load(Ordering::Acquire) {
                        break;
                    }
                    if vulkan_av1 {
                        // The AV1 session is synchronous; reuse its prediction
                        // state across every source image in output order.
                        let data = context.encode_slot(slot, index % keyframe_interval == 0);
                        let failed = data.is_none();
                        if result_tx.send((index, data)).is_err() {
                            break;
                        }
                        free_tx.send(slot).ok();
                        if failed {
                            break;
                        }
                        continue;
                    }
                    while context.encoded_in_flight() >= 4 {
                        if let Some((frame_index, data, source_slot)) = context.collect_encoded() {
                            result_tx.send((frame_index, Some(data))).ok();
                            free_tx.send(source_slot).ok();
                        } else {
                            break;
                        }
                    }
                    let force_keyframe = index % keyframe_interval == 0;
                    if context
                        .submit_encode_slot(slot, index, force_keyframe)
                        .is_none()
                    {
                        result_tx.send((index, None)).ok();
                        free_tx.send(slot).ok();
                    }
                }
                while let Some((frame_index, data, source_slot)) = context.collect_encoded() {
                    result_tx.send((frame_index, Some(data))).ok();
                    free_tx.send(source_slot).ok();
                }
            })
            .context("failed to spawn Vulkan encoder thread")?;
        let mut stdin = ffmpeg_stdin.take().unwrap();
        let writer_failed = std::sync::Arc::clone(&vulkan_transport_failed);

        let writer = std::thread::Builder::new()
            .name("ffmpeg-writer".to_owned())
            .spawn(move || -> std::io::Result<u64> {
                let result = (|| {
                    let mut busy: u64 = 0;
                    let mut next = 0u64;
                    if vulkan_av1 {
                        stdin.write_all(&av1_ivf_header(vw, vh, fps, out_frames))?;
                    }
                    // The encoder thread submits and collects sequentially,
                    // so bitstreams arrive in frame order.
                    while let Ok((index, data)) = result_rx.recv() {
                        let Some(data) = data else {
                            return Err(std::io::Error::other(
                                "Vulkan encoder produced no bitstream",
                            ));
                        };
                        if index != next {
                            return Err(std::io::Error::new(
                                std::io::ErrorKind::InvalidData,
                                format!("out-of-order Vulkan frame {index}, expected {next}"),
                            ));
                        }
                        let t = Instant::now();
                        if vulkan_av1 {
                            stdin.write_all(&(data.len() as u32).to_le_bytes())?;
                            stdin.write_all(&next.to_le_bytes())?;
                        }
                        stdin.write_all(&data)?;
                        busy += t.elapsed().as_nanos() as u64;
                        next += 1;
                    }
                    if next != out_frames {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::UnexpectedEof,
                            format!("Vulkan encoder produced {next}/{out_frames} frames"),
                        ));
                    }
                    let t = Instant::now();
                    stdin.flush()?;
                    busy += t.elapsed().as_nanos() as u64;
                    Ok(busy)
                })();
                if result.is_err() {
                    writer_failed.store(true, Ordering::Release);
                }
                result
            })
            .context("failed to spawn ffmpeg writer thread")?;
        (
            Some(VulkanPipe {
                job_tx,
                nv12_raw,
                copy_signals,
                free: (0..slot_count).collect(),
                free_rx,
            }),
            None,
            writer,
            Some(encoder_thread),
            None,
        )
    } else if let Some(readback) = ffmpeg_nv12.take() {
        let ptrs = readback.writer_ptrs();
        let frame_bytes = readback.frame_size();
        let slot_count = readback.slot_count();
        let stats = std::sync::Arc::new(Nv12Stats::default());
        let writer_stats = std::sync::Arc::clone(&stats);
        let (ready_tx, ready_rx) = mpsc::channel::<(u64, usize)>();
        let (free_tx, free_rx) = mpsc::channel::<usize>();
        let mut stdin = ffmpeg_stdin.take().unwrap();

        // The writer reads each completed staging mapping in place (no
        // intermediate host pool) and returns the readback slot as soon
        // as its `write_all` finishes, so the render thread never copies
        // a frame and only blocks when all readback slots are in use.
        let writer = std::thread::Builder::new()
            .name("nv12-writer".to_owned())
            .spawn(move || -> std::io::Result<u64> {
                let result: std::io::Result<u64> = (|| -> std::io::Result<u64> {
                    let mut busy_ns = 0u64;
                    let mut next = 0u64;
                    while let Ok((index, slot)) = ready_rx.recv() {
                        if index != next {
                            return Err(std::io::Error::new(
                                std::io::ErrorKind::InvalidData,
                                format!("out-of-order NV12 frame {index}, expected {next}"),
                            ));
                        }
                        let src = unsafe {
                            std::slice::from_raw_parts(ptrs[slot] as *const u8, frame_bytes)
                        };
                        busy_ns += writer_stats.write.record_write(&mut stdin, src)?;
                        writer_stats.outstanding.fetch_sub(1, Ordering::Relaxed);
                        next += 1;
                        free_tx.send(slot).ok();
                    }
                    if next != out_frames {
                        return Err(std::io::Error::new(
                            std::io::ErrorKind::UnexpectedEof,
                            format!("NV12 writer received {next}/{out_frames} frames"),
                        ));
                    }
                    let start = Instant::now();
                    stdin.flush()?;
                    busy_ns += start.elapsed().as_nanos() as u64;
                    Ok(busy_ns)
                })();
                if let Err(error) = &result {
                    if let Ok(mut slot) = writer_stats.error.lock() {
                        *slot = Some(error.to_string());
                    }
                }
                result
            })
            .context("failed to spawn ffmpeg writer thread")?;
        (
            None,
            None,
            writer,
            None,
            Some(Nv12Pipe {
                readback,
                free: (0..slot_count).collect(),
                free_rx,
                in_flight: [None, None],
                ready_tx: Some(ready_tx),
                stats,
            }),
        )
    } else {
        let pipeline = std::sync::Arc::new(FramePipeline::new(frame_size));
        let mut stdin = ffmpeg_stdin.take().unwrap();
        let shared = std::sync::Arc::clone(&pipeline);

        let writer = std::thread::Builder::new()
            .name("ffmpeg-writer".to_owned())
            .spawn(move || shared.write_to(&mut stdin))
            .context("failed to spawn ffmpeg writer thread")?;
        (None, Some(pipeline), writer, None, None)
    };

    fn submit_frame(
        pipeline: &FramePipeline,
        target: &RenderTarget,
        frame_size: usize,
    ) -> Result<(f64, f64)> {
        let acquire_start = Instant::now();
        let buf = pipeline.acquire_buf()?;
        let pool_wait = acquire_start.elapsed().as_secs_f64();
        let base = pipeline.pool_addrs[buf] as *mut u8;

        let quad_context = miniquad_context();
        let dma_start = Instant::now();
        let out = unsafe { std::slice::from_raw_parts_mut(base, frame_size) };
        target
            .texture
            .raw_miniquad_texture_handle()
            .read_pixels(quad_context, out);
        let dma_wait = dma_start.elapsed().as_secs_f64();

        pipeline.push_job(buf);
        Ok((dma_wait, pool_wait))
    }

    let frames10 = (out_frames / 10).max(1);
    let mut next_mark = frames10;
    let mut step_time = Instant::now();
    let show = |done: u64, label: &str, step_time: &mut Instant| {
        let p = (done as f64 / out_frames.max(1) as f64).min(1.0);
        let pct = (p * 100.0).ceil() as i8;
        let fill = (p * 20.).round() as usize;
        info!(
            "Rendering: [{}{}] {:>3}% | Time: {} | Frames: {}/{}",
            "█".repeat(fill),
            " ".repeat(20 - fill),
            pct,
            label,
            done,
            out_frames
        );
        *step_time = Instant::now();
    };

    // log
    let mut dma_wait_time: f64 = 0.0;
    let mut output_index: u64 = 0;
    let mut pool_wait_time: f64 = 0.0;
    let mut slot_wait_time: f64 = 0.0;
    let mut fence_wait_time: f64 = 0.0;
    let mut update_time: f64 = 0.0;
    let mut scene_render_time: f64 = 0.0;
    let mut yuv_convert_time: f64 = 0.0;
    let mut nv12_submit_time: f64 = 0.0;
    let gl = unsafe { get_internal_gl() };
    let spawn_s = mark!("ffmpeg spawn + threads");
    let loop_start_time = Instant::now();

    for frame in 0..frame_count {
        let current_frame_time = frame as f64 * frame_duration;
        my_time.set(current_frame_time);
        let keep = frame >= skip;
        let mut offscreen_slot = None;
        let mut nv12_read_slot = None;

        if keep {
            // NV12 readback and offscreen Vulkan H.264 both render into the
            // double-buffered MSAA/YUV targets, so the command-ring acquire
            // (and its fence wait) lives in one place for both.
            if nv12_pipe.is_some() || (vulkan_offscreen && vulkan_pipe.is_some()) {
                let context = miniquad_context().vulkan_context().unwrap();
                let wait_start = Instant::now();
                let frame_slot = context.begin_offscreen_frame();
                fence_wait_time += wait_start.elapsed().as_secs_f64();

                if let Some(pipe) = &mut nv12_pipe {
                    // The fence wait above covers the previous use of this
                    // command slot, so its NV12 staging copy is complete and
                    // can go straight to the writer thread without a CPU copy.
                    pipe.release_finished(frame_slot)?;
                    nv12_read_slot = Some(pipe.acquire_slot()?);
                }
                offscreen_slot = Some(frame_slot);
            }
            let mst_index = offscreen_slot.unwrap_or(0);
            mst_slot.set(mst_index);
            let input = msts[mst_index].input();
            gl.quad_gl.render_pass(Some(input.render_pass));
        }
        // Frame 0 was already updated by the pre-roll above.
        if frame != 0 {
            let update_start = Instant::now();
            main.update()?;
            update_time += update_start.elapsed().as_secs_f64();
        }
        if !keep {
            continue;
        }
        let render_start = Instant::now();
        main.render(&mut painter)?;
        scene_render_time += render_start.elapsed().as_secs_f64();

        let done = ffmpeg_frames.load(Ordering::Relaxed).min(out_frames);
        if done >= next_mark {
            let label = format!("{:.2}s", step_time.elapsed().as_secs_f32());
            show(done, &label, &mut step_time);
            next_mark = done + frames10;
        }

        if let Some(frame_slot) = offscreen_slot {
            let yuv = &yuvs[frame_slot];
            let convert_start = Instant::now();
            yuv.convert(&msts[frame_slot].output());
            yuv_convert_time += convert_start.elapsed().as_secs_f64();
            if let Some(pipe) = &mut nv12_pipe {
                let read_slot = nv12_read_slot.take().unwrap();
                let context = miniquad_context().vulkan_context().unwrap();
                let submit_start = Instant::now();
                context.record_yuv_copy_to_staging(
                    yuv.y_index,
                    yuv.uv_index,
                    pipe.readback.buffer_raw(read_slot),
                    vw,
                    vh,
                );
                context.finish_offscreen_frame();
                nv12_submit_time += submit_start.elapsed().as_secs_f64();
                pipe.in_flight[frame_slot] = Some((output_index, read_slot));
                output_index += 1;
            } else if let Some(pipe) = &mut vulkan_pipe {
                if vulkan_transport_failed.load(Ordering::Acquire) {
                    bail!("Vulkan encoder or ffmpeg video transport failed");
                }
                let wait_start = Instant::now();
                let slot = pipe
                    .free
                    .pop_front()
                    .or_else(|| pipe.free_rx.recv().ok())
                    .context("Vulkan encoder stopped before returning a source image")?;
                slot_wait_time += wait_start.elapsed().as_secs_f64();
                let signal = pipe.copy_signals[slot];
                let submit_start = Instant::now();
                {
                    let context = miniquad_context().vulkan_context().unwrap();
                    context.record_yuv_copy_to_image(
                        yuv.y_index,
                        yuv.uv_index,
                        pipe.nv12_raw[slot],
                        signal,
                        vw,
                        vh,
                    );
                    context.finish_offscreen_frame();
                }
                nv12_submit_time += submit_start.elapsed().as_secs_f64();
                pipe.job_tx.send((output_index, slot)).ok();
                output_index += 1;
            }
        } else if let Some(pipe) = &mut vulkan_pipe {
            // Vulkan AV1 encodes straight from the YUV textures without the
            // offscreen command ring.
            if vulkan_transport_failed.load(Ordering::Acquire) {
                bail!("Vulkan encoder or ffmpeg video transport failed");
            }
            let wait_start = Instant::now();
            let slot = pipe
                .free
                .pop_front()
                .or_else(|| pipe.free_rx.recv().ok())
                .context("Vulkan encoder stopped before returning a source image")?;
            slot_wait_time += wait_start.elapsed().as_secs_f64();
            if let Some(yuv) = yuvs.first() {
                let convert_start = Instant::now();
                yuv.convert(&msts[0].output());
                yuv_convert_time += convert_start.elapsed().as_secs_f64();
                let context = miniquad_context().vulkan_context().unwrap();
                context.copy_nv12_from_textures(yuv.y_index, yuv.uv_index, pipe.nv12_raw[slot]);
                pipe.job_tx.send((output_index, slot)).ok();
                output_index += 1;
            }
        } else {
            let (dma, pool) =
                submit_frame(pipeline.as_ref().unwrap(), &msts[0].output(), frame_size)?;
            dma_wait_time += dma;
            pool_wait_time += pool;
        }
        send(IPCEvent::Frame);
    }

    let loop_wall = loop_start_time.elapsed().as_secs_f64().max(1e-9);
    mark!("render loop");
    let backlog_at_end = output_index.saturating_sub(ffmpeg_frames.load(Ordering::Relaxed));
    drop(vulkan_pipe);
    if let Some(thread) = encoder_thread {
        thread.join().ok();
    }
    if let Some(context) = miniquad_context().vulkan_context() {
        context.wait_offscreen_idle();
    }
    if let Some(pipeline) = &pipeline {
        pipeline.push_stop();
    }
    if let Some(pipe) = &mut nv12_pipe {
        // Drain the last two command-ring frames in output order.  Dropping
        // `ready_tx` is the writer's stop signal; it finishes the queued
        // slots, checks the frame count, flushes stdin and exits before
        // `writer.join()` below.
        let mut tail: Vec<(u64, usize)> = pipe
            .in_flight
            .iter_mut()
            .filter_map(|entry| entry.take())
            .collect();
        tail.sort_unstable_by_key(|(index, _)| *index);
        let tx = pipe
            .ready_tx
            .as_ref()
            .context("NV12 writer already stopped")?;
        for (index, read_slot) in tail {
            pipe.stats.hand_off(tx, index, read_slot)?;
        }
        drop(pipe.ready_tx.take());
    }
    let writer_busy = match writer.join() {
        Ok(Ok(busy)) => busy as f64 / 1e9,
        Ok(Err(err)) => bail!("failed to write frames to ffmpeg: {err}"),
        Err(_) => bail!("ffmpeg writer thread panicked"),
    };
    let video_status = proc.wait()?;
    if let Some(pipe) = &nv12_pipe {
        slot_wait_time += pipe.stats.slot_wait_ns.load(Ordering::Relaxed) as f64 / 1e9;
    }
    mark!("drain + finalize");
    let _ = phase;
    let video_stderr = video_stderr.join().unwrap_or_default();
    if !video_stderr.trim().is_empty() {
        warn!("[ffmpeg:video]\n{}", video_stderr.trim());
    }
    if !video_status.success() {
        bail!("ffmpeg muxing failed ({video_status})");
    }
    let elapsed = render_start_time.elapsed();
    let wall = elapsed.as_secs_f64().max(1e-9);
    let swap_wait_s = miniquad_context()
        .vulkan_context()
        .map(|c| c.frame_wait_ns as f64 / 1e9)
        .unwrap_or(0.0);
    let handoff = if let Some(pipe) = &nv12_pipe {
        let stats = &pipe.stats;
        handoff_summary(&Handoff {
            label: "NV12",
            slots: pipe.readback.slot_count(),
            frame_bytes: pipe.readback.frame_size(),
            blocked: stats.slot_blocks.load(Ordering::Relaxed),
            wait_ns: stats.slot_wait_ns.load(Ordering::Relaxed),
            wait_max_ns: stats.slot_wait_max_ns.load(Ordering::Relaxed),
            queue_max: stats.queue_max.load(Ordering::Relaxed),
            write: &stats.write,
        })
    } else if let Some(pipeline) = &pipeline {
        handoff_summary(&Handoff {
            label: "RGBA pool",
            slots: pipeline.pool.len(),
            frame_bytes: pipeline.pool.first().map(|b| b.len()).unwrap_or(0),
            blocked: pipeline.acquire_blocks.load(Ordering::Relaxed),
            wait_ns: pipeline.acquire_wait_ns.load(Ordering::Relaxed),
            wait_max_ns: pipeline.acquire_max_ns.load(Ordering::Relaxed),
            queue_max: pipeline.queue_max.load(Ordering::Relaxed),
            write: &pipeline.write,
        })
    } else {
        "none".to_owned()
    };
    let written = ffmpeg_frames.load(Ordering::Relaxed);
    if written > 0 {
        show(written.min(out_frames), "Final frame", &mut step_time);
    }
    let busy =
        (loop_wall - dma_wait_time - pool_wait_time - slot_wait_time - fence_wait_time).max(1e-9);
    let excluded_setup = mixing_s + audio_s + probe_s + spawn_s;
    let video_wall = (wall - excluded_setup).max(1e-9);
    let video_fps = if written > 0 {
        format!("{:.0}", written as f64 / video_wall)
    } else {
        "n/a".to_owned()
    };
    let total_wall = process_start.elapsed().as_secs_f64().max(1e-9);
    info!(
        "Render stats: time {:.2?} | loop {:.2}s {:.0} fps (idle {:.1}%) | video {} fps, {} frames, setup {:.2}s (audio {:.2}s, probe {:.2}s, spawn {:.2}s) | stages update {:.2}s, scene {:.2}s, yuv {:.2}s, submit {:.2}s | waits dma {:.2}s, pool {:.2}s, slot {:.2}s, fence {:.2}s, swap {:.2}s | writer {:.1}% | {} | backlog {} | e2e {:.2}s",
        elapsed,
        loop_wall,
        out_frames as f64 / busy,
        (1.0 - busy / loop_wall) * 100.0,
        video_fps,
        written,
        excluded_setup,
        mixing_s + audio_s,
        probe_s,
        spawn_s,
        update_time,
        scene_render_time,
        yuv_convert_time,
        nv12_submit_time,
        dma_wait_time,
        pool_wait_time,
        slot_wait_time,
        fence_wait_time,
        swap_wait_s,
        writer_busy / wall * 100.,
        handoff,
        backlog_at_end,
        total_wall,
    );

    send(IPCEvent::Done(total_wall));
    Ok(())
}

mod yuv_shader {
    pub const VERTEX: &str = r#"#version 450 core
layout(location = 0) in vec3 position;
layout(location = 1) in vec2 texcoord;
layout(location = 2) in vec4 color0;

layout(set = 0, binding = 0) uniform Uniforms {
    mat4 Projection;
    mat4 Model;
    vec4 _Time;
};

layout(location = 0) out vec2 uv;

void main() {
    gl_Position = vec4(position.xy, 0.0, 1.0);
    uv = vec2(texcoord.x, 1.0 - texcoord.y);
}"#;

    pub const Y: &str = r#"#version 450 core
layout(set = 0, binding = 0) uniform Uniforms {
    mat4 Projection;
    mat4 Model;
    vec4 _Time;
};
layout(location = 0) in vec2 uv;
layout(set = 0, binding = 3) uniform sampler2D tex;
layout(location = 0) out vec4 FragColor;

void main() {
    vec2 size = vec2(textureSize(tex, 0));
    vec2 st = clamp(uv, vec2(0.5) / size, vec2(1.0) - vec2(0.5) / size);
    vec3 c = texture(tex, st).rgb;
    float y = (16.0 + 219.0 * (0.2126 * c.r + 0.7152 * c.g + 0.0722 * c.b)) / 255.0;
    FragColor = vec4(y, 0.0, 0.0, 1.0);
}"#;

    pub const UV: &str = r#"#version 450 core
layout(set = 0, binding = 0) uniform Uniforms {
    mat4 Projection;
    mat4 Model;
    vec4 _Time;
};
layout(location = 0) in vec2 uv;
layout(set = 0, binding = 3) uniform sampler2D tex;
layout(location = 0) out vec4 FragColor;

void main() {
    vec2 size = vec2(textureSize(tex, 0));
    vec2 st = clamp(uv, vec2(0.5) / size, vec2(1.0) - vec2(0.5) / size);
    vec3 c = texture(tex, st).rgb;
    float u = (128.0 + 224.0 * (-0.114572 * c.r - 0.385428 * c.g + 0.5 * c.b)) / 255.0;
    float v = (128.0 + 224.0 * (0.5 * c.r - 0.454153 * c.g - 0.045847 * c.b)) / 255.0;
    FragColor = vec4(u, v, 0.0, 1.0);
}"#;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgba_pool_scales_down_for_large_frames() {
        for (width, height) in [(1920, 1080), (3840, 2160), (7680, 4320)] {
            let frame_size = width * height * 4;
            let count = FramePipeline::pool_size(frame_size);
            assert!((1..=32).contains(&count));
            assert!(count * frame_size <= POOL_TARGET_BYTES);
        }
        assert_eq!(FramePipeline::pool_size(7680 * 4320 * 4), 2);
        assert_eq!(FramePipeline::pool_size(POOL_TARGET_BYTES + 1), 1);
    }

    #[cfg(windows)]
    fn probe_command(script: &str) -> Command {
        let mut command = cmd_hidden("powershell");
        command.args(["-NoProfile", "-NonInteractive", "-Command", script]);
        command
    }

    #[cfg(windows)]
    #[test]
    fn encoder_probe_reports_failures_and_drains_large_stderr() -> Result<()> {
        let command = probe_command(
            "[Console]::Error.Write(('x' * 131072)); [Console]::Error.Write('finished'); exit 7",
        );
        let (available, stderr) = run_encoder_probe(command, "fixture", Duration::from_secs(10))?;
        assert!(!available);
        assert_eq!(stderr.len(), ENCODER_PROBE_STDERR_LIMIT);
        assert!(stderr.bytes().all(|byte| byte == b'x'));
        Ok(())
    }

    #[cfg(windows)]
    #[test]
    fn encoder_probe_terminates_a_stalled_process() -> Result<()> {
        let command =
            probe_command("[Console]::Error.Write('probe started'); Start-Sleep -Seconds 30");
        let start = Instant::now();
        let (available, stderr) = run_encoder_probe(command, "fixture", Duration::from_secs(2))?;
        assert!(!available);
        assert!(stderr.contains("timed out"));
        assert!(start.elapsed() < Duration::from_secs(10));
        Ok(())
    }

    #[test]
    fn keyframe_interval_default_matches_legacy_fps_times_two() {
        for fps in [1, 24, 25, 30, 60, 120, 240] {
            assert_eq!(
                keyframe_interval_frames(fps, 2.0),
                (fps as u64 * 2).max(1),
                "fps={fps}"
            );
        }
    }

    #[test]
    fn keyframe_interval_clamps_and_rounds() {
        let fps = 60;
        assert_eq!(keyframe_interval_frames(fps, 1.0), fps as u64);
        assert_eq!(keyframe_interval_frames(fps, 1.5), 2 * fps as u64);
        assert_eq!(keyframe_interval_frames(fps, 2.49), 2 * fps as u64);
        assert_eq!(keyframe_interval_frames(fps, 2.5), 3 * fps as u64);
        assert_eq!(keyframe_interval_frames(fps, 10.0), 10 * fps as u64);
        assert_eq!(keyframe_interval_frames(fps, 0.0), fps as u64);
        assert_eq!(keyframe_interval_frames(fps, -3.0), fps as u64);
        assert_eq!(keyframe_interval_frames(fps, 11.0), 10 * fps as u64);
        assert_eq!(keyframe_interval_frames(fps, 1e9), 10 * fps as u64);
        assert_eq!(keyframe_interval_frames(fps, f64::NAN), 2 * fps as u64);
        assert_eq!(keyframe_interval_frames(fps, f64::INFINITY), 2 * fps as u64);
        assert_eq!(
            keyframe_interval_frames(fps, f64::NEG_INFINITY),
            2 * fps as u64
        );
        assert_eq!(
            keyframe_interval_frames(u32::MAX, 10.0),
            u32::MAX as u64 * 10
        );
        assert_eq!(keyframe_interval_frames(0, 2.0), 1);
    }

    #[test]
    fn keyframe_interval_gop_fits_u32_for_max_fps() {
        let gop = keyframe_interval_frames(u32::MAX, 10.0).min(u32::MAX as u64) as u32;
        assert_eq!(gop, u32::MAX);
        assert!(gop > 0);
    }
}
