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
  HoldPartialCover: boolean;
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
  scoreAmin: boolean;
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
