export interface ChartInfo {
  name: string;
  level: string;
  charter: string;
  composer: string;
  illustrator: string;
  illustration?: string;

  tip: string | null;

  aspectRatio: number;
  backgroundDim: number;
  holdPartialCover: boolean;
}

export interface TaskDeviceProgress {
  name: string;
  fps: number;
  /** Frames this device has contributed so far. */
  frames: number;
  /** Frames allotted to this device for the run (its own progress bar span). */
  assigned: number;
}

export type TaskStatus =
  | {
      type: 'pending';
    }
  | {
      type: 'loading';
    }
  | {
      type: 'mixing';
    }
  | {
      type: 'rendering';
      progress: number;
      fps: number;
      encoder_fps: number;
      estimate: number;
      multi_gpu: boolean;
      devices: TaskDeviceProgress[];
    }
  | {
      type: 'done';
      duration: number;
      output: string;
    }
  | {
      type: 'canceled';
    }
  | {
      type: 'failed';
      error: string;
    };

export interface Task {
  id: number;
  name: string;
  output: string;
  path: string;
  cover: string;
  status: TaskStatus;
}

export interface RenderConfig {
  resolution: number[];
  ffmpegPreset: string;
  endingLength: number;
  disableLoading: boolean;
  chartDebug: boolean;
  flidX: boolean;
  showProgressText: boolean;
  showTimeText: boolean;
  chartRatio: number;
  bufferSize: number;
  combo: string;
  watermark: string;
  background: boolean;
  fps: number;
  hardwareAccel: boolean;
  multiGpu?: boolean;
  videoCodec: string;
  bitrateControl: string;
  bitrate: string;
  targetAudio: number;
  video: boolean;
  audioBit?: number;
  audioFormat: string;
  encoder?: string;

  aggressive: boolean;
  challengeColor: string;
  challengeRank: number;
  disableEffect: boolean;
  doubleHint: boolean;
  fxaa: boolean;
  noteScale: number;
  particle: boolean;
  playerAvatar: string | null;
  playerName: string;
  playerRks: number;
  sampleCount: number;
  resPackPath: string | null;
  speed: number;
  volumeMusic: number;
  volumeSfx: number;
  handSplit: boolean;
  noteSpeedFactor: number;

  uiScore: boolean;
  uiName: boolean;
  uiLine: boolean;
  uiLevel: boolean;
  uiCombo: boolean;
  uiPb: boolean;
  uiPause: boolean;
  bar: boolean;
  ffmpegThread: boolean;
  scoreAim: boolean;
}

export interface RPEChart {
  name: string;
  id: string;
  path: string;
  illustration: string;
  charter: string;
}

export interface FileDropEvent {
  paths: string[];
  position: { x: number; y: number };
}

/* ===== Multi-GPU global settings (CONFIG_DIR/multi_gpu.json; commands get/set_multi_gpu_settings) ===== */

/**
 * Saved identity of one physical adapter. `vendorId` + `deviceId` identify the model;
 * `index` (raw Vulkan enumeration position = MINIQUAD_VULKAN_DEVICE_INDEX) disambiguates
 * identical cards and is a hint across driver updates. `name` is display/diagnostic only.
 */
export interface MultiGpuDeviceRef {
  index: number;
  vendorId: number;
  deviceId: number;
  name: string;
}

export interface MultiGpuScheduleSettings {
  sampleSeconds: number;
  primaryChunkSeconds: number;
  auxChunkSeconds: number;
}

/** Payload of `get_multi_gpu_settings` / `set_multi_gpu_settings`. `version` is hidden metadata (always 1). */
export interface MultiGpuSettings {
  version: number;
  enabled: boolean;
  disabledDevices: MultiGpuDeviceRef[];
  primaryDevice: MultiGpuDeviceRef | null;
  includeIntegrated: boolean;
  maxDevices: number | null;
  schedule: MultiGpuScheduleSettings;
  keyframeIntervalSeconds: number;
  preflightTimeoutSeconds: number;
  workerProfile: boolean;
}

export type VulkanDeviceType = 'other' | 'integrated' | 'discrete' | 'virtual' | 'cpu';

/** One adapter from `get_vulkan_adapters`. Capability wording is "reports encode support", never "guaranteed". */
export interface VulkanAdapter {
  index: number;
  name: string;
  vendorId: number;
  deviceId: number;
  apiVersion: number;
  integrated: boolean;
  deviceType: VulkanDeviceType;
  h264Encode: boolean;
  hevcEncode: boolean;
  av1Encode: boolean;
  sampleCounts: number[];
  videoEncodeQueueFamily: number | null;
}

/** Return payload of `get_vulkan_adapters`. `selected` is always null (UI must not present an active GPU). */
export interface VulkanAdapters {
  adapters: VulkanAdapter[];
  selected: number | null;
}
