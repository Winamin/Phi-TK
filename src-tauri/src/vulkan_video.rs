use ash::vk;
use ash::vk::Handle;

use crate::vulkan_encode::{VideoFns, VulkanVideoCodec, VulkanVideoEncoder};

/// One NV12 image the renderer can fill while the encoder is busy with the
/// previous one.  The images are separate from the encoder session: a single
/// session encodes every frame in order, whichever source image it comes from.
struct SourceImage {
    image: vk::Image,
    view: vk::ImageView,
    /// Owns the image's memory; kept alive as long as the context.
    memory: vk::DeviceMemory,
}

pub struct VideoContext {
    pub device: ash::Device,
    pub instance: ash::Instance,
    pub(crate) fns: VideoFns,
    pub(crate) encoder: VulkanVideoEncoder,
    pub queue: vk::Queue,
    pub physical_device: vk::PhysicalDevice,
    pub command_pool: vk::CommandPool,
    sources: Vec<SourceImage>,
    /// One semaphore per NV12 source image: graphics signals it after copying
    /// Y/UV into that slot; video waits on it before encoding the slot.
    copy_semaphores: Vec<vk::Semaphore>,
    pub width: u32,
    pub height: u32,
}

impl VideoContext {
    /// Create one H.264 encoder session plus `source_count` NV12 source images.
    ///
    /// Every frame must be encoded by the *same* session for P-frame
    /// prediction to make sense.  The images are what the renderer pipelines:
    /// it fills one while the encoder is still busy with another.  (Using one
    /// session per image would make each session see only every Nth frame,
    /// and its P frames would reference pictures the decoder has already
    /// dropped — so every frame had to be an IDR, which is what made renders
    /// enormous.)
    pub fn new(width: u32, height: u32, qp: u8, source_count: usize) -> Option<Self> {
        Self::new_with_codec(width, height, qp, source_count, VulkanVideoCodec::H264)
    }

    /// Create an AV1 session sharing the renderer's Vulkan device.
    pub fn new_av1(width: u32, height: u32, qp: u8, source_count: usize) -> Option<Self> {
        Self::new_with_codec(width, height, qp, source_count, VulkanVideoCodec::AV1)
    }

    /// Create an HEVC session sharing the renderer's Vulkan device.
    pub fn new_hevc(width: u32, height: u32, qp: u8, source_count: usize) -> Option<Self> {
        Self::new_with_codec(width, height, qp, source_count, VulkanVideoCodec::H265)
    }

    fn new_with_codec(
        width: u32,
        height: u32,
        qp: u8,
        source_count: usize,
        codec: VulkanVideoCodec,
    ) -> Option<Self> {
        let context = macroquad::window::miniquad_context().vulkan_context()?;
        let queue_family = context.video_queue_family?;
        let graphics_family = context.queue_family_index;
        let families = if graphics_family == queue_family {
            vec![queue_family]
        } else {
            vec![graphics_family, queue_family]
        };
        // `video_queue` comes from miniquad's ash 0.37 while this crate links
        // ash 0.38, so the source type cannot be named here.
        #[allow(clippy::missing_transmute_annotations)]
        let queue = vk::Queue::from_raw(unsafe { std::mem::transmute(context.video_queue) });
        let raw_instance: u64 = unsafe { std::mem::transmute(context.instance.handle()) };
        let raw_device: u64 = unsafe { std::mem::transmute(context.device.handle()) };
        let raw_physical: u64 = unsafe { std::mem::transmute(context.physical_device) };
        let entry = unsafe { ash::Entry::load().ok()? };
        let instance =
            unsafe { ash::Instance::load(entry.static_fn(), vk::Instance::from_raw(raw_instance)) };
        let device =
            unsafe { ash::Device::load(instance.fp_v1_0(), vk::Device::from_raw(raw_device)) };
        let fns = unsafe { VideoFns::load(&entry, &instance, &device)? };
        let mut encoder = unsafe {
            let create = match codec {
                VulkanVideoCodec::H264 => VulkanVideoEncoder::try_new_h264,
                VulkanVideoCodec::H265 => VulkanVideoEncoder::try_new_hevc,
                VulkanVideoCodec::AV1 => VulkanVideoEncoder::try_new_av1,
            };
            create(
                &device,
                &instance,
                vk::PhysicalDevice::from_raw(raw_physical),
                &fns,
                queue_family,
                width,
                height,
                qp,
                false,
            )?
        };
        let physical_device = vk::PhysicalDevice::from_raw(raw_physical);
        let command_pool = unsafe {
            device
                .create_command_pool(
                    &vk::CommandPoolCreateInfo::default()
                        .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER)
                        .queue_family_index(queue_family),
                    None,
                )
                .ok()?
        };
        let (coded_width, coded_height) = encoder.coded_dimensions();
        let mut sources = Vec::with_capacity(source_count.max(1));
        for _ in 0..source_count.max(1) {
            let source = unsafe {
                create_source_image(
                    &device,
                    &instance,
                    physical_device,
                    &families,
                    coded_width,
                    coded_height,
                )
            };
            let Some(source) = source else {
                // No source has been submitted yet, so partial construction
                // can release the whole ring without waiting for the GPU.
                unsafe {
                    for source in &sources {
                        destroy_source_image(&device, source);
                    }
                    device.destroy_command_pool(command_pool, None);
                    encoder.destroy(&device, &fns);
                }
                return None;
            };
            sources.push(source);
        }
        unsafe { initialize_sources(&device, queue, command_pool, &sources) }?;
        let copy_semaphores = (0..sources.len())
            .map(|_| unsafe {
                device
                    .create_semaphore(&vk::SemaphoreCreateInfo::default(), None)
                    .ok()
            })
            .collect::<Option<Vec<_>>>()?;
        Some(Self {
            device,
            instance,
            fns,
            encoder,
            queue,
            physical_device,
            command_pool,
            sources,
            copy_semaphores,
            width,
            height,
        })
    }

    pub fn source_count(&self) -> usize {
        self.sources.len()
    }

    pub fn enable_av1_cbr(&mut self, bitrate: u64, fps: u32, gop_size: u32) -> bool {
        self.encoder.enable_av1_cbr(bitrate, fps, gop_size)
    }

    /// Raw `VkImage` handle for `slot`, for `copy_nv12_from_textures` and
    /// `record_yuv_copy_to_image`.
    pub fn nv12_raw(&self, slot: usize) -> u64 {
        self.sources[slot].image.as_raw()
    }

    /// Raw `VkSemaphore` signalled when the graphics copy into `slot` lands.
    pub fn copy_semaphore_raw(&self, slot: usize) -> u64 {
        self.copy_semaphores[slot].as_raw()
    }

    /// Encode the NV12 image in `slot`.  Must be called in output order on one
    /// thread; the session keeps the prediction state between calls.
    pub fn encode_slot(&mut self, slot: usize, force_keyframe: bool) -> Option<Vec<u8>> {
        let source = &self.sources[slot];
        unsafe {
            self.encoder
                .encode(
                    &self.device,
                    &self.fns,
                    self.queue,
                    self.command_pool,
                    source.image,
                    source.view,
                    force_keyframe,
                )
                .map(|(bitstream, _)| bitstream)
        }
    }

    /// Submit the NV12 image in `source_slot` without waiting for the encode
    /// fence.  The video queue waits on the slot's copy semaphore (signalled
    /// by the graphics queue after writing the NV12 planes), so the encode
    /// overlaps the graphics queue.  The caller collects completed frames and
    /// gets the source slot back through [`Self::collect_encoded`].
    pub fn submit_encode_slot(
        &mut self,
        source_slot: usize,
        frame_index: u64,
        force_keyframe: bool,
    ) -> Option<()> {
        let wait_semaphore = self.copy_semaphores[source_slot];
        unsafe {
            self.encoder.submit_async(
                &self.device,
                &self.fns,
                self.queue,
                self.command_pool,
                self.sources[source_slot].view,
                source_slot,
                frame_index,
                force_keyframe,
                wait_semaphore,
            )
        }
    }

    /// Wait for the oldest submitted frame.
    /// Returns `(frame index, bitstream, source image slot)`.
    pub fn collect_encoded(&mut self) -> Option<(u64, Vec<u8>, usize)> {
        unsafe { self.encoder.collect_async(&self.device) }
    }

    pub fn encoded_in_flight(&self) -> usize {
        self.encoder.async_in_flight()
    }
}

/// Allocate one NV12 image shared by the graphics and video queues. The whole
/// source ring is transitioned to GENERAL together after allocation.
unsafe fn create_source_image(
    device: &ash::Device,
    instance: &ash::Instance,
    physical_device: vk::PhysicalDevice,
    families: &[u32],
    width: u32,
    height: u32,
) -> Option<SourceImage> {
    let image_create = vk::ImageCreateInfo::default()
        .image_type(vk::ImageType::TYPE_2D)
        .format(vk::Format::G8_B8R8_2PLANE_420_UNORM)
        .extent(vk::Extent3D {
            width,
            height,
            depth: 1,
        })
        .mip_levels(1)
        .array_layers(1)
        .samples(vk::SampleCountFlags::TYPE_1)
        .tiling(vk::ImageTiling::OPTIMAL)
        .usage(vk::ImageUsageFlags::VIDEO_ENCODE_SRC_KHR | vk::ImageUsageFlags::TRANSFER_DST)
        .sharing_mode(if families.len() > 1 {
            vk::SharingMode::CONCURRENT
        } else {
            vk::SharingMode::EXCLUSIVE
        })
        .queue_family_indices(families)
        .initial_layout(vk::ImageLayout::UNDEFINED);
    let image = unsafe { device.create_image(&image_create, None).ok()? };
    let requirements = unsafe { device.get_image_memory_requirements(image) };
    let memory_properties =
        unsafe { instance.get_physical_device_memory_properties(physical_device) };
    let memory_type = (0..memory_properties.memory_type_count).find(|index| {
        requirements.memory_type_bits & (1 << index) != 0
            && memory_properties.memory_types[*index as usize]
                .property_flags
                .contains(vk::MemoryPropertyFlags::DEVICE_LOCAL)
    });
    let Some(memory_type) = memory_type else {
        unsafe { device.destroy_image(image, None) };
        return None;
    };
    let memory = match unsafe {
        device.allocate_memory(
            &vk::MemoryAllocateInfo::default()
                .allocation_size(requirements.size)
                .memory_type_index(memory_type),
            None,
        )
    } {
        Ok(memory) => memory,
        Err(_) => {
            unsafe { device.destroy_image(image, None) };
            return None;
        }
    };
    if unsafe { device.bind_image_memory(image, memory, 0) }.is_err() {
        unsafe {
            device.destroy_image(image, None);
            device.free_memory(memory, None);
        }
        return None;
    }
    let view = match unsafe {
        device.create_image_view(
            &vk::ImageViewCreateInfo::default()
                .image(image)
                .view_type(vk::ImageViewType::TYPE_2D)
                .format(vk::Format::G8_B8R8_2PLANE_420_UNORM)
                .subresource_range(vk::ImageSubresourceRange {
                    aspect_mask: vk::ImageAspectFlags::COLOR,
                    base_mip_level: 0,
                    level_count: 1,
                    base_array_layer: 0,
                    layer_count: 1,
                }),
            None,
        )
    } {
        Ok(view) => view,
        Err(_) => {
            unsafe {
                device.destroy_image(image, None);
                device.free_memory(memory, None);
            }
            return None;
        }
    };

    Some(SourceImage {
        image,
        memory,
        view,
    })
}

unsafe fn destroy_source_image(device: &ash::Device, source: &SourceImage) {
    unsafe {
        device.destroy_image_view(source.view, None);
        device.destroy_image(source.image, None);
        device.free_memory(source.memory, None);
    }
}

/// One submit and queue wait initializes the complete source ring. Doing this
/// per image made a 16-slot worker perform 16 serial startup submissions.
unsafe fn initialize_sources(
    device: &ash::Device,
    queue: vk::Queue,
    command_pool: vk::CommandPool,
    sources: &[SourceImage],
) -> Option<()> {
    let init = unsafe {
        device
            .allocate_command_buffers(
                &vk::CommandBufferAllocateInfo::default()
                    .command_pool(command_pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(1),
            )
            .ok()?[0]
    };
    unsafe {
        device
            .begin_command_buffer(
                init,
                &vk::CommandBufferBeginInfo::default()
                    .flags(vk::CommandBufferUsageFlags::ONE_TIME_SUBMIT),
            )
            .ok()?;
        let barriers: Vec<_> = sources
            .iter()
            .map(|source| {
                vk::ImageMemoryBarrier::default()
                    .src_access_mask(vk::AccessFlags::empty())
                    .dst_access_mask(vk::AccessFlags::MEMORY_READ | vk::AccessFlags::MEMORY_WRITE)
                    .old_layout(vk::ImageLayout::UNDEFINED)
                    .new_layout(vk::ImageLayout::GENERAL)
                    .src_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                    .dst_queue_family_index(vk::QUEUE_FAMILY_IGNORED)
                    .image(source.image)
                    .subresource_range(vk::ImageSubresourceRange {
                        aspect_mask: vk::ImageAspectFlags::COLOR,
                        base_mip_level: 0,
                        level_count: 1,
                        base_array_layer: 0,
                        layer_count: 1,
                    })
            })
            .collect();
        device.cmd_pipeline_barrier(
            init,
            vk::PipelineStageFlags::TOP_OF_PIPE,
            vk::PipelineStageFlags::ALL_COMMANDS,
            vk::DependencyFlags::empty(),
            &[],
            &[],
            &barriers,
        );
        device.end_command_buffer(init).ok()?;
        let command_buffers = [init];
        let submit = vk::SubmitInfo::default().command_buffers(&command_buffers);
        device
            .queue_submit(queue, &[submit], vk::Fence::null())
            .ok()?;
        device.queue_wait_idle(queue).ok()?;
        device.free_command_buffers(command_pool, &[init]);
    }
    Some(())
}
