//! Vulkan rendering coordinated across isolated physical devices.
mod coordinator;
mod mux;
mod prepare;
mod process;
mod progress;
mod protocol;
mod worker;

const PROGRESS_INTERVAL: std::time::Duration = std::time::Duration::from_millis(200);

pub(crate) use prepare::prepare;
pub(crate) use worker::worker_main;
