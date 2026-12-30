use crate::{
    common::resolve_output_dir,
    render::{DeviceProgress, IPCEvent, RenderParams},
    ASSET_PATH,
};
use anyhow::Result;
use chrono::Local;
use prpr::fs;
use serde::Serialize;
use std::{
    io::Write,
    ops::DerefMut,
    path::PathBuf,
    process::Stdio,
    sync::{
        atomic::{AtomicBool, Ordering},
        Arc,
    },
    time::Instant,
};
use tauri::{AppHandle, Emitter};
use tempfile::NamedTempFile;
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader},
    sync::{mpsc, Mutex},
    task::JoinHandle,
};
use tracing::{error, info};

#[derive(Serialize, Clone)]
#[serde(rename_all = "snake_case", tag = "type")]
pub enum TaskStatus {
    Pending,
    Loading,
    Mixing,
    Rendering {
        encoder_fps: u64,
        progress: f64,
        fps: u64,
        estimate: f64,
        multi_gpu: bool,
        devices: Vec<DeviceProgress>,
    },
    Done {
        duration: f64,
        output: String,
    },
    Canceled,
    Failed {
        error: String,
    },
}

#[derive(Clone, Serialize)]
struct RenderProgressPayload {
    progress: f64,
    fps: f64,
    estimate: f64,
}

fn emit_render_progress(app: &AppHandle, progress: f64, fps: f64, estimate: f64) {
    let _ = app.emit(
        "render-progress",
        RenderProgressPayload {
            progress,
            fps,
            estimate,
        },
    );
}

/// Load and sanitize the persisted multi-GPU settings without letting a broken
/// or unreadable file fail a render. Blocking file I/O runs off the runtime
/// worker; `macroquad::prelude::warn!` is used because the GUI process installs
/// no `tracing` subscriber, which would drop the diagnostic.
async fn load_multi_gpu_settings() -> crate::multi_gpu::MultiGpuSettings {
    match tokio::task::spawn_blocking(crate::multi_gpu::load_for_config_dir).await {
        Ok(Ok(settings)) => settings.sanitized(),
        Ok(Err(e)) => {
            macroquad::prelude::warn!("Multi-GPU settings unreadable; using defaults: {e:#}");
            crate::multi_gpu::MultiGpuSettings::default()
        }
        Err(e) => {
            macroquad::prelude::warn!("Multi-GPU settings load task failed; using defaults: {e}");
            crate::multi_gpu::MultiGpuSettings::default()
        }
    }
}

pub struct Task {
    id: u32,
    name: String,
    cover: NamedTempFile,
    output: PathBuf,

    params: RenderParams,
    status: Mutex<TaskStatus>,
    request_cancel: AtomicBool,
    last_fps_update: Mutex<Instant>,
}

impl Task {
    async fn new(id: u32, mut params: RenderParams, output_path: Option<PathBuf>) -> Result<Self> {
        // Snapshot the global multi-GPU settings at enqueue time; later saves
        // apply only to tasks posted afterwards. Settings are never allowed to
        // fail a render: unreadable files fall back to defaults.
        params.multi_gpu_settings = load_multi_gpu_settings().await;
        let chart_path = params.path.clone();
        let mut fs = tokio::task::spawn_blocking(move || fs::fs_from_file(&chart_path))
            .await
            .map_err(|e| anyhow::anyhow!("chart open task failed: {e}"))??;
        let info = fs::load_info(fs.deref_mut()).await?;
        let mut cover = NamedTempFile::new()?;
        let video = match (
            params.config.video,
            params.config.audio_format.to_lowercase().as_str(),
        ) {
            // FLAC and Opus are not MOV-native codecs; the render side muxes them
            // into MP4, so the output name must match.
            (_, "flac") | (_, "opus") => "mp4",
            (true, _) => "mov",
            _ => "mp4",
        };
        cover.write_all(&fs.load_file(&info.illustration).await?)?;

        let level: String = info
            .level
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .to_string();
        let safe_name: String = info
            .name
            .chars()
            .filter(|&it| it == '-' || it == '_' || it == ' ' || it.is_alphanumeric())
            .collect();
        let file_name = format!(
            "{} {safe_name}_{level}.{video}",
            Local::now().format("%Y-%m-%d %H-%M-%S")
        );

        let output = resolve_output_dir(output_path.as_deref())?.join(file_name);

        Ok(Self {
            id,
            name: info.name,
            cover,
            output,

            params,
            status: Mutex::new(TaskStatus::Pending),
            request_cancel: AtomicBool::default(),
            last_fps_update: Mutex::new(Instant::now()),
        })
    }

    pub async fn run(&self, app: &AppHandle) -> Result<()> {
        info!("Task #{} started ({})", self.id, self.params.path.display());

        *self.status.lock().await = TaskStatus::Loading;
        emit_render_progress(app, 0.0, 0.0, 0.0);

        let mut cmd = tokio::process::Command::new(std::env::current_exe()?);
        cmd.arg("render")
            .arg(ASSET_PATH.get().unwrap())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        #[cfg(target_os = "windows")]
        {
            const CREATE_NO_WINDOW: u32 = 0x08000000;
            const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x00004000;
            cmd.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
        }
        let mut child = cmd.spawn()?;
        let mut stdin = child.stdin.take().unwrap();
        let stdout = child.stdout.take().unwrap();
        // Drain logs while rendering. Waiting until exit can fill stderr and
        // block a renderer that is coordinating multiple GPU processes.
        let mut stderr = child.stderr.take().unwrap();
        let stderr_reader = tokio::spawn(async move {
            let mut bytes = Vec::new();
            stderr.read_to_end(&mut bytes).await.map(|_| bytes)
        });

        stdin
            .write_all(format!("{}\n", serde_json::to_string(&self.params)?).as_bytes())
            .await?;
        stdin
            .write_all(format!("{}\n", serde_json::to_string(&self.output)?).as_bytes())
            .await?;
        stdin.flush().await?;

        let mut lines = BufReader::new(stdout).lines();
        let mut total = 0;
        let mut frame_count: u64 = 0;
        let mut last_fps: usize = 0;
        let mut last_progress_emit = Instant::now();
        loop {
            let line = tokio::select! {
                line = lines.next_line() => line?,
                _ = tokio::time::sleep(std::time::Duration::from_millis(100)) => {
                    if self.request_cancel.load(Ordering::Relaxed) {
                        #[cfg(target_os = "windows")]
                        if let Some(pid) = child.id() {
                            let _ = crate::render::cmd_hidden("taskkill")
                                .args(["/PID", &pid.to_string(), "/T", "/F"]).output();
                        }
                        let _ = child.kill().await;
                        let _ = child.wait().await;
                        stderr_reader.abort();
                        *self.status.lock().await = TaskStatus::Canceled;
                        return Ok(());
                    }
                    continue;
                }
            };
            let Some(line) = line else { break };
            let Ok(event): Result<IPCEvent, _> = serde_json::from_str(line.trim()) else {
                continue;
            };
            match event {
                IPCEvent::StartMixing => {
                    *self.status.lock().await = TaskStatus::Mixing;
                    emit_render_progress(app, 0.0, 0.0, 0.0);
                }
                IPCEvent::StartRender(total_frame) => {
                    frame_count = 0; // a failed multi-GPU attempt can restart
                    *self.status.lock().await = TaskStatus::Rendering {
                        progress: 0.,
                        fps: 0,
                        encoder_fps: 0,
                        estimate: 0.,
                        multi_gpu: false,
                        devices: Vec::new(),
                    };
                    total = total_frame;
                    emit_render_progress(app, 0.0, 0.0, 0.0);
                }
                IPCEvent::EncoderFps(fps) => {
                    let mut status = self.status.lock().await;
                    if let TaskStatus::Rendering { encoder_fps, .. } = &mut *status {
                        *encoder_fps = fps.max(0.0).round() as u64;
                    }
                }
                IPCEvent::Frame => {
                    frame_count += 1;
                    if frame_count % 10 == 0 {
                        let now = Instant::now();
                        let mut last_update = self.last_fps_update.lock().await;
                        let elapsed = now.duration_since(*last_update).as_secs_f64();
                        if elapsed > 0.0 {
                            last_fps = (10.0 / elapsed) as usize;
                        }
                        *last_update = now;
                    }

                    let prev_encoder_fps = {
                        let guard = self.status.lock().await;
                        match &*guard {
                            TaskStatus::Rendering { encoder_fps, .. } => *encoder_fps,
                            _ => 0,
                        }
                    };
                    let rate = if prev_encoder_fps > 0 {
                        prev_encoder_fps as f64
                    } else {
                        last_fps.max(1) as f64
                    };
                    let estimate = total.saturating_sub(frame_count).max(1) as f64 / rate;

                    *self.status.lock().await = TaskStatus::Rendering {
                        progress: frame_count as f64 / total.max(1) as f64,
                        fps: last_fps as u64,
                        encoder_fps: prev_encoder_fps,
                        estimate,
                        multi_gpu: false,
                        devices: Vec::new(),
                    };
                    if last_progress_emit.elapsed().as_millis() >= 100 {
                        last_progress_emit = Instant::now();
                        emit_render_progress(
                            app,
                            frame_count as f64 / total.max(1) as f64,
                            rate,
                            estimate,
                        );
                    }
                }
                IPCEvent::Frames(count, fps) => {
                    frame_count = frame_count.saturating_add(count).min(total);
                    let rate = fps.max(1.0);
                    let estimate = total.saturating_sub(frame_count) as f64 / rate;
                    *self.status.lock().await = TaskStatus::Rendering {
                        progress: frame_count as f64 / total.max(1) as f64,
                        fps: rate.round() as u64,
                        encoder_fps: rate.round() as u64,
                        estimate,
                        multi_gpu: false,
                        devices: Vec::new(),
                    };
                    emit_render_progress(
                        app,
                        frame_count as f64 / total.max(1) as f64,
                        rate,
                        estimate,
                    );
                }
                IPCEvent::MultiProgress {
                    frames,
                    fps,
                    devices,
                } => {
                    // The coordinator reports absolute contributed frames; keep
                    // the task counter monotonic so a stale or reordered update
                    // cannot move progress backwards.
                    let frames = frames.min(total);
                    frame_count = frame_count.max(frames);
                    let mut status = self.status.lock().await;
                    if let TaskStatus::Rendering {
                        progress,
                        fps: status_fps,
                        encoder_fps,
                        estimate,
                        multi_gpu,
                        devices: status_devices,
                    } = &mut *status
                    {
                        let rate = fps.max(1.0);
                        *progress = frame_count as f64 / total.max(1) as f64;
                        *status_fps = fps.round() as u64;
                        *encoder_fps = fps.round() as u64;
                        *estimate = total.saturating_sub(frame_count) as f64 / rate;
                        *multi_gpu = true;
                        *status_devices = devices;
                    }
                    let rate = fps.max(1.0);
                    let estimate = total.saturating_sub(frame_count) as f64 / rate;
                    emit_render_progress(
                        app,
                        frame_count as f64 / total.max(1) as f64,
                        rate,
                        estimate,
                    );
                }
                IPCEvent::Done(duration) => {
                    let output = child.wait_with_output().await?;
                    let stdout = String::from_utf8(output.stdout)
                        .unwrap_or_else(|_| "Invalid output".to_owned());
                    let stderr = String::from_utf8(stderr_reader.await??)
                        .unwrap_or_else(|_| "Invalid output".to_owned());
                    if !output.status.success() {
                        *self.status.lock().await = TaskStatus::Failed { error: stderr };
                        return Ok(());
                    }
                    *self.status.lock().await = TaskStatus::Done {
                        duration,
                        output: format!("[STDOUT]\n{stdout}\n\n[STDERR]\n{stderr}"),
                    };
                    let _ = app.emit("render-done", duration);
                    return Ok(());
                }
            }
            if self.request_cancel.load(Ordering::Relaxed) {
                #[cfg(target_os = "windows")]
                if let Some(pid) = child.id() {
                    use std::os::windows::process::CommandExt;
                    let _ = std::process::Command::new("taskkill")
                        .args(["/PID", &pid.to_string(), "/T", "/F"])
                        .creation_flags(0x08000000)
                        .output();
                }
                let _ = child.kill().await;
                let _ = child.wait().await;
                stderr_reader.abort();
                *self.status.lock().await = TaskStatus::Canceled;
                return Ok(());
            }
        }

        let output = child.wait_with_output().await?;
        let stderr = stderr_reader.await??;
        if !output.status.success() {
            *self.status.lock().await = TaskStatus::Failed {
                error: format!(
                    "Child process exited abnormally ({:?})\n\n{}",
                    output.status.code(),
                    String::from_utf8(stderr)?
                ),
            };
            return Ok(());
        }

        Ok(())
    }

    pub fn cancel(&self) {
        self.request_cancel.store(true, Ordering::Relaxed);
    }

    pub async fn to_view(&self) -> TaskView {
        TaskView {
            id: self.id,
            name: self.name.clone(),
            output: self.output.clone(),
            path: self.params.path.display().to_string(),
            cover: self.cover.path().display().to_string(),
            status: self.status.lock().await.clone(),
        }
    }
}

#[derive(Serialize)]
pub struct TaskView {
    id: u32,
    name: String,
    output: PathBuf,
    path: String,
    cover: String,
    status: TaskStatus,
}

pub struct TaskQueue {
    sender: mpsc::UnboundedSender<Arc<Task>>,
    worker: JoinHandle<()>,

    tasks: Mutex<Vec<Arc<Task>>>,
}
impl TaskQueue {
    pub fn new(app: AppHandle) -> Self {
        let (sender, mut receiver) = mpsc::unbounded_channel::<Arc<Task>>();
        let task = tokio::spawn(async move {
            while let Some(task) = receiver.recv().await {
                if let Err(err) = task.run(&app).await {
                    error!("Failed to render: {err:?}");
                    *task.status.lock().await = TaskStatus::Failed {
                        error: format!("{err:?}"),
                    };
                }
            }
        });

        Self {
            sender,
            worker: task,

            tasks: Mutex::default(),
        }
    }

    pub async fn post(&self, params: RenderParams, output_path: Option<PathBuf>) -> Result<u32> {
        let mut guard = self.tasks.lock().await;
        let id = guard.len() as u32;
        let task = Arc::new(Task::new(id, params, output_path).await?);
        guard.push(Arc::clone(&task));
        self.sender.send(task)?;

        Ok(id)
    }

    pub async fn tasks(&self) -> Vec<TaskView> {
        let guard = self.tasks.lock().await;
        let mut result = Vec::with_capacity(guard.capacity());
        for task in guard.iter() {
            result.push(task.to_view().await);
        }
        result.reverse();
        result
    }

    pub async fn cancel(&self, id: u32) {
        self.tasks.lock().await[id as usize].cancel();
    }
}

impl Drop for TaskQueue {
    fn drop(&mut self) {
        self.worker.abort();
    }
}
