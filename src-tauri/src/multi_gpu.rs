//! Vulkan rendering coordinated across isolated physical devices.
mod coordinator;
mod mux;
mod prepare;
mod process;
mod progress;
mod protocol;
pub(crate) mod settings;
mod worker;

const PROGRESS_INTERVAL: std::time::Duration = std::time::Duration::from_millis(200);

pub(crate) use prepare::prepare;
pub(crate) use settings::{
    load_for_config_dir, parse_settings_json, save_for_config_dir, MultiGpuSettings,
    DEFAULT_KEYFRAME_INTERVAL_SECONDS,
};
pub(crate) use worker::worker_main;
