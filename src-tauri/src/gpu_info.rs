use ash::vk;
use serde::Serialize;
use std::ffi::CStr;
use tauri::ipc::InvokeError;

const SAMPLE_COUNTS: [u32; 7] = [1, 2, 4, 8, 16, 32, 64];

/// `VK_QUEUE_GRAPHICS_BIT`.
const GRAPHICS_QUEUE_BIT: u32 = 0x1;
/// `VK_QUEUE_VIDEO_ENCODE_BIT_KHR` (ash 0.38 has no named constant for it).
const VIDEO_ENCODE_QUEUE_BIT: u32 = 0x40;
/// `VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU` (matches prpr's `RenderDevice.integrated`).
const INTEGRATED_GPU_TYPE: i32 = 1;
/// `VK_KHR_video_encode_av1` (ash 0.38 has no `KHR_VIDEO_ENCODE_AV1_NAME` constant).
const VIDEO_ENCODE_AV1_NAME: &CStr = c"VK_KHR_video_encode_av1";

#[derive(Serialize)]
pub struct MsaaSupport {
    device: String,
    counts: Vec<u32>,
}

#[tauri::command]
pub async fn get_msaa_sample_counts() -> Result<MsaaSupport, InvokeError> {
    tokio::task::spawn_blocking(query)
        .await
        .map_err(|e| InvokeError::from_anyhow(anyhow::anyhow!("MSAA probe task failed: {e}")))?
        .map_err(InvokeError::from_anyhow)
}

fn sample_counts(limits: &vk::PhysicalDeviceLimits) -> Vec<u32> {
    let supported = limits.framebuffer_color_sample_counts;
    SAMPLE_COUNTS
        .into_iter()
        .filter(|samples| {
            supported.contains(vk::SampleCountFlags::from_raw(
                1u32 << samples.trailing_zeros(),
            ))
        })
        .collect()
}

/// Owns the loader handle and the `VkInstance` so `destroy_instance` runs on
/// every exit path, including a panic unwinding inside `spawn_blocking`.
struct InstanceGuard {
    instance: ash::Instance,
    /// Keeps the Vulkan loader mapped until after `instance` is destroyed
    /// (`Drop::drop` runs before fields are dropped).
    _entry: ash::Entry,
}

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        unsafe { self.instance.destroy_instance(None) };
    }
}

/// Creates a `VkInstance` requesting Vulkan 1.0 for physical-device enumeration.
unsafe fn create_instance(entry: &ash::Entry) -> Result<ash::Instance, vk::Result> {
    let app_info = vk::ApplicationInfo::default().api_version(vk::make_api_version(0, 1, 0, 0));
    let instance_info = vk::InstanceCreateInfo::default().application_info(&app_info);
    entry.create_instance(&instance_info, None)
}

fn query() -> anyhow::Result<MsaaSupport> {
    unsafe {
        let entry = ash::Entry::load()?;
        let created = create_instance(&entry)?;
        let guard = InstanceGuard {
            instance: created,
            _entry: entry,
        };
        let instance = &guard.instance;

        let physical_device = instance
            .enumerate_physical_devices()?
            .into_iter()
            .find(|device| {
                instance
                    .get_physical_device_queue_family_properties(*device)
                    .iter()
                    .any(|family| family.queue_flags.contains(vk::QueueFlags::GRAPHICS))
            });

        let Some(physical_device) = physical_device else {
            anyhow::bail!("no Vulkan device with a graphics queue");
        };

        let properties = instance.get_physical_device_properties(physical_device);
        let counts = sample_counts(&properties.limits);
        let device = CStr::from_ptr(properties.device_name.as_ptr())
            .to_string_lossy()
            .into_owned();

        Ok(MsaaSupport { device, counts })
    }
}

/// One physical Vulkan adapter as reported by a standalone enumeration. Field
/// names/values mirror prpr's `RenderDevice` (`render_devices()`), see
/// `multi_gpu/prepare.rs` logs.
#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct VulkanAdapter {
    /// Raw position in `vkEnumeratePhysicalDevices()` — never compacted after filtering.
    /// Equal to `RenderDevice.index` and the value passed as `MINIQUAD_VULKAN_DEVICE_INDEX`.
    /// Typed `u32` to match `DeviceRef.index` and the frontend normalizer.
    pub index: u32,
    pub name: String,
    pub vendor_id: u32,
    pub device_id: u32,
    pub api_version: u32,
    /// `device_type.as_raw() == 1` (same as prpr `RenderDevice.integrated`).
    pub integrated: bool,
    /// "other" | "integrated" | "discrete" | "virtual" | "cpu".
    pub device_type: &'static str,
    pub h264_encode: bool,
    pub hevc_encode: bool,
    /// Reported for parity/information; multi-GPU rejects AV1.
    pub av1_encode: bool,
    /// Same MSAA ladder as `get_msaa_sample_counts` (`SAMPLE_COUNTS`).
    pub sample_counts: Vec<u32>,
    /// First queue family with `VK_QUEUE_VIDEO_ENCODE_BIT_KHR` (raw `& 0x40`), else null.
    pub video_encode_queue_family: Option<u32>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VulkanAdapters {
    pub adapters: Vec<VulkanAdapter>,
    /// Always `None`/null: standalone ash cannot know miniquad's window adapter, and
    /// reading miniquad state from a Tauri command thread is unsafe.
    pub selected: Option<u32>,
}

#[tauri::command]
pub async fn get_vulkan_adapters() -> Result<VulkanAdapters, InvokeError> {
    tokio::task::spawn_blocking(query_adapters)
        .await
        .map_err(|e| {
            InvokeError::from_anyhow(anyhow::anyhow!("Vulkan adapter probe task failed: {e}"))
        })?
        .map_err(InvokeError::from_anyhow)
}

fn query_adapters() -> anyhow::Result<VulkanAdapters> {
    unsafe {
        let entry =
            ash::Entry::load().map_err(|e| anyhow::anyhow!("Vulkan loader unavailable: {e}"))?;
        let created = create_instance(&entry)
            .map_err(|e| anyhow::anyhow!("Vulkan instance creation failed: {e}"))?;
        let guard = InstanceGuard {
            instance: created,
            _entry: entry,
        };
        let instance = &guard.instance;

        let mut adapters = Vec::new();
        for (position, device) in instance
            .enumerate_physical_devices()?
            .into_iter()
            .enumerate()
        {
            // prpr parity: graphics queue bit raw & 1.
            let families = instance.get_physical_device_queue_family_properties(device);
            if !families
                .iter()
                .any(|f| f.queue_flags.as_raw() & GRAPHICS_QUEUE_BIT != 0)
            {
                continue;
            }
            let properties = instance.get_physical_device_properties(device);
            // prpr parity: extension enumeration failure drops the device.
            let Ok(extensions) = instance.enumerate_device_extension_properties(device) else {
                continue;
            };
            let has = |name: &CStr| {
                extensions
                    .iter()
                    .any(|e| e.extension_name_as_c_str().is_ok_and(|n| n == name))
            };
            // prpr parity: video encode queue flag raw & 0x40.
            let video_queue_family = families
                .iter()
                .position(|f| f.queue_flags.as_raw() & VIDEO_ENCODE_QUEUE_BIT != 0)
                .map(|i| i as u32);
            let video = has(vk::KHR_VIDEO_QUEUE_NAME)
                && has(vk::KHR_VIDEO_ENCODE_QUEUE_NAME)
                && video_queue_family.is_some();
            let device_type = match properties.device_type.as_raw() {
                INTEGRATED_GPU_TYPE => "integrated",
                2 => "discrete",
                3 => "virtual",
                4 => "cpu",
                _ => "other",
            };
            adapters.push(VulkanAdapter {
                // Raw enumerate position, never compacted after filtering.
                index: u32::try_from(position).unwrap_or(u32::MAX),
                name: CStr::from_ptr(properties.device_name.as_ptr())
                    .to_string_lossy()
                    .into_owned(),
                vendor_id: properties.vendor_id,
                device_id: properties.device_id,
                api_version: properties.api_version,
                integrated: properties.device_type.as_raw() == INTEGRATED_GPU_TYPE,
                device_type,
                h264_encode: video && has(vk::KHR_VIDEO_ENCODE_H264_NAME),
                hevc_encode: video && has(vk::KHR_VIDEO_ENCODE_H265_NAME),
                av1_encode: video && has(VIDEO_ENCODE_AV1_NAME),
                sample_counts: sample_counts(&properties.limits),
                video_encode_queue_family: video_queue_family,
            });
        }
        Ok(VulkanAdapters {
            adapters,
            selected: None,
        })
    }
}
