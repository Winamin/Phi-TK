<i18n>
en:
  resolution: Resolution
  resolution-custom: Custom
  resolution-custom-label: Custom Resolution
  resolution-custom-hint: 'Width x height, with each dimension at least 1, e.g. 3440x1440'
  resolution-invalid: 'Enter a valid resolution with positive integer dimensions, e.g. 3440x1440'
  fps-invalid: 'Enter a valid positive whole-number frame rate'
  resolution-desc: Presets cover common sizes; pick Custom to type your own
  fps-desc: Higher frame rates look smoother and make larger files
  encoder-select-desc: Auto prefers a hardware encoder
  ffmpeg-preset-desc: Slower presets squeeze more quality out of the same size
  video-format-desc: MP4 plays anywhere; MOV suits multichannel audio
  bitrate-control-desc: CRF holds quality, CBR holds the bitrate
  bitrate-desc: Lower values look better and weigh more
  audio-format-desc: FLAC is lossless, WAV uncompressed, the rest are lossy
  audio-bit-depth-desc: Only applies to WAV
  target_audio-desc: Match the source rate to skip resampling
  chart_ratio-desc: Scales the chart to fit the frame
  note-speed-factor-desc: Higher speed spreads notes further apart
  respack-desc: Read from the game folder; refresh to rescan
  note-scale-desc: Size of the note textures on screen
  render-list-desc: Elements drawn into the video
  player-avatar-desc: Shown on the result screen
  challenge-rank-desc: 1 to 4, as in the game
  ffmpeg-thread-desc: Runs encoding on more threads, at a cost to CPU
  double-hint-desc: Highlights notes that are hit together
  disable-particle-desc: Skips particle effects
  disable-effect-desc: Skips judgement effects
  background-desc: Draws the background only
  bar-desc: Draws the judgement bar
  score-anim-desc: Animates score changes
  chart_debug-desc: Shows debug information on the frame
  flid_x-desc: Mirrors the chart horizontally
  hand-split-desc: Splits notes by hand
  ffmpeg-preset: Preset
  video-codec: Encoder
  encoder-select: Hardware Encoder
  encoder-auto: Auto
  encoder-nvenc: NVIDIA NVENC
  encoder-qsv: Intel QSV
  encoder-amf: AMD AMF
  encoder-vulkan: Vulkan
  encoder-dx12: DirectX 12
  encoder-dx12-hint: This ffmpeg build usually only ships hevc_d3d12va; if the selected codec has no DX12 encoder it falls back in the order HEVC, H.264, AV1
  encoder-hw-off: Hardware acceleration is off; software encoding is used
  h264-extent-hint: Hardware H.264 is limited to 4096x4096; larger sizes automatically switch to HEVC
  encoder-cpu: CPU Software
  fps: FPS
  hw-accel: Hardware Acceleration
  multi-gpu: Multi-GPU rendering
  multi-gpu-tips: Use multiple GPUs to render a single chart faster; requires hardware acceleration with Auto or Vulkan H.264/HEVC encoding
  hw-accel-tips: Improve speed, slightly reduce quality
  fxaa: FXAA
  fxaa-tips: Causes blur, not recommended
  sample-count: Sample Count
  sample-count-off: Off (1x)
  bitrate-control: Bitrate Control
  bitrate: Bitrate (kbps)
  ffmpeg-thread: Thread Optimization
  video-format: Video Format
  video-format-flac-error: Not available with FLAC audio
  video-format-opus-error: Opus audio is only supported in MP4
  player-avatar: Avatar
  player-name: Name
  player-rks: RKS
  challenge-color: Challenge Color
  challenge-colors: White,Green,Blue,Red,Golden,Rainbow
  challenge-rank: Challenge Rank
  respack: Resource Pack
  respack-default: '[Default]'
  score-anim: Score Anim
  note-scale: Note Scale
  render: UI Display
  double-hint: Double Hint
  aggressive: Aggressive Optimization
  aggressive-tips: May cause notes to disappear
  disable-particle: No Particles
  disable-effect: No Effects
  volume-music: Music Volume
  volume-sfx: SFX Volume
  audio-format: Audio Format
  audio-bit-depth: Bit Depth
  ending-length: Ending Duration
  disable-loading: Skip Loading
  disable-loading-tips: May have issues
  chart_debug: Debug Mode
  chart_ratio: Chart Scale
  buffer_size: Buffer Size
  target_audio: Sample Rate
  combo: COMBO Text
  watermark: Watermark
  flid_x: Mirror
  background: BG Only
  hand-split: Hand Split
  note-speed-factor: Note Speed
  bar: Judge Bar
  render-list: Judge Line,Score,Combo,Level,Name,Progress,Percent,Time,Pause
  stack-prev: Previous page
  stack-next: Next page
  presets: Presets
  preset-create-title: Preset name
  preset-created: Preset created
  preset-deleted: Preset deleted
  preset-replaced: Preset replaced
  preset-cannot-use-default: Cannot use 'default'
  default-preset: Default
  back: Back

  preset-new: New
  preset-save: Save
  preset-delete: Delete
  refresh: Refresh
  open-folder: Open folder

  settings: Settings
  cat:
    preset: Presets
    output: Output
    recording: Recording
    game: Game
    graphics: Effects
    player: Player
    debug: Debug

  group:
    resolution-fps: Resolution & Frame Rate
    encoder: 'Encoder & Format'
    bitrate: Bitrate
    performance: 'Performance & quality'
    volume: Volume
    audio-format: Audio Format
    chart-scale: Chart Scale & Note Speed
    text-ending: Text & Ending
    respack: Resource Pack
    note-scale: Note Scale
    effects: Effects
    ui: UI Display
    profile: Profile
    challenge: Challenge Mode
    debug: Debug Options

zh-CN:
  resolution: 分辨率
  resolution-custom: 自定义
  resolution-custom-label: 自定义分辨率
  resolution-custom-hint: 宽×高，每个尺寸至少为 1，例如 3440x1440
  resolution-invalid: 请输入有效的正整数分辨率，例如 3440x1440
  fps-invalid: 请输入有效的正整数帧率
  resolution-desc: 预设覆盖常见尺寸，选「自定义」可手动输入
  fps-desc: 帧率越高越流畅，文件也越大
  encoder-select-desc: 自动会优先使用硬件编码
  ffmpeg-preset-desc: 越慢的预设，同体积下画质越好
  video-format-desc: MP4 兼容性最好，MOV 更适合多声道
  bitrate-control-desc: CRF 恒定质量，CBR 恒定码率
  bitrate-desc: 数值越低画质越好，文件也越大
  audio-format-desc: FLAC 无损、WAV 未压缩，其余为有损
  audio-bit-depth-desc: 仅在 WAV 格式下生效
  target_audio-desc: 与源音频采样率一致可避免重采样
  chart_ratio-desc: 缩放谱面以适配画面
  note-speed-factor-desc: 流速越高，音符在画面上越分散
  respack-desc: 从游戏目录读取，刷新可重新扫描
  note-scale-desc: 音符贴图在画面中的大小
  render-list-desc: 勾选后该元素会画进视频
  player-avatar-desc: 会显示在结算画面中
  challenge-rank-desc: 与游戏内一致，1 到 4
  ffmpeg-thread-desc: 多线程并行编码，会占用更多 CPU
  double-hint-desc: 双押时高亮对应的音符
  disable-particle-desc: 不渲染粒子特效
  disable-effect-desc: 不渲染判定特效
  background-desc: 只把背景画进视频
  bar-desc: 把判定条画进视频
  score-anim-desc: 显示分数变化的动画
  chart_debug-desc: 在画面上显示调试信息
  flid_x-desc: 左右翻转谱面
  hand-split-desc: 按手序拆分音符
  ffmpeg-preset: 编码预设
  video-codec: 编码器
  encoder-select: 硬件编码器
  encoder-auto: 自动选择
  encoder-nvenc: NVIDIA NVENC
  encoder-qsv: Intel QSV
  encoder-amf: AMD AMF
  encoder-vulkan: Vulkan
  encoder-dx12: DirectX 12
  encoder-dx12-hint: 此 ffmpeg 构建通常只带 hevc_d3d12va；若所选编码格式没有对应的 DX12 编码器，会按 HEVC、H.264、AV1 顺序回退
  encoder-hw-off: 硬件加速已关闭，将使用软件编码
  h264-extent-hint: 硬件 H.264 上限为 4096×4096，超过后会自动改用 HEVC
  encoder-cpu: CPU 软编码
  fps: 帧率
  hw-accel: 硬件加速
  multi-gpu: 多卡渲染
  multi-gpu-tips: 调用多张显卡以提升单谱面渲染速度；需开启硬件加速并使用内置 Vulkan H.264/HEVC 编码（自动或 Vulkan）
  hw-accel-tips: 提升速度，略微降低质量
  fxaa: FXAA 抗锯齿
  fxaa-tips: 会导致画面模糊
  sample-count: 采样数
  sample-count-off: 关闭
  bitrate-control: 码率控制
  bitrate: 码率（kbps）
  ffmpeg-thread: 线程优化
  video-format: 视频格式
  video-format-flac-error: FLAC 音频下不可用
  video-format-opus-error: Opus 音频仅支持 MP4 容器
  player-avatar: 头像
  player-name: 名称
  player-rks: RKS
  challenge-color: 课题颜色
  challenge-colors: 白,绿,蓝,红,金,彩
  score-anim: 分数动画
  challenge-rank: 课题等级
  respack: 资源包
  respack-default: '[默认]'
  note-scale: 音符缩放
  render: UI 显示
  double-hint: 双押提示
  aggressive: 激进优化
  aggressive-tips: 可能导致音符消失
  disable-particle: 禁用粒子
  disable-effect: 禁用特效
  volume-music: 音乐音量
  volume-sfx: 音效音量
  audio-format: 音频格式
  audio-bit-depth: 位深度
  ending-length: 结算时长
  disable-loading: 渲染时跳过加载
  disable-loading-tips: 跳过加载界面
  chart_debug: 调试模式
  chart_ratio: 谱面缩放
  buffer_size: 缓冲区
  target_audio: 采样率
  combo: COMBO 文本
  watermark: 水印
  flid_x: 镜像
  background: 仅背景显示
  hand-split: 手序拆解
  note-speed-factor: 流速
  bar: 判定条显示
  render-list: 判定线,分数,连击,等级,名字,进度,百分比,时间,暂停
  stack-prev: 上一页
  stack-next: 下一页
  presets: 预设
  preset-create-title: 预设名称
  preset-created: 预设已创建
  preset-deleted: 预设已删除
  preset-replaced: 预设已替换
  preset-cannot-use-default: 不能使用 default
  default-preset: 默认
  back: 返回

  preset-new: 新建
  preset-save: 保存
  preset-delete: 删除
  refresh: 刷新
  open-folder: 打开文件夹

  settings: 设置
  cat:
    preset: 预设
    output: 输出
    recording: 录制
    game: 游戏
    graphics: 效果
    player: 玩家
    debug: 调试

  group:
    resolution-fps: 分辨率与帧率
    encoder: 编码器与格式
    bitrate: 码率
    performance: 性能与画质
    volume: 音量
    audio-format: 音频格式
    chart-scale: 谱面缩放与流速
    text-ending: 文本与结算
    respack: 资源包
    note-scale: 音符缩放
    effects: 效果开关
    ui: UI 显示
    profile: 个人信息
    challenge: 课题模式
    debug: 调试选项
</i18n>

<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, reactive, ref, shallowRef, watch } from 'vue';
import { useI18n } from 'vue-i18n';
const { t } = useI18n();

import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { toast, anyFilter, toastError, validateFields } from '@/common';
import { getMsaaSupport } from '@/msaa';
import { advanceSpring } from '@/motion';
import type { RenderConfig } from '@/model';
import CardCrumb from './CardCrumb.vue';
import CardSearch from './CardSearch.vue';
import PageCurl from './PageCurl.vue';
import ConfigReveal from './ConfigReveal.vue';
import TipSwitch from './TipSwitch.vue';
import MdSelect from './md/MdSelect.vue';
import MdSlider from './md/MdSlider.vue';
import MdTextField from './md/MdTextField.vue';

// eslint-disable-next-line @typescript-eslint/no-unused-vars
defineProps<{ initAspectRatio?: number }>();
const RESOLUTIONS = [
  { value: '1280x720', title: '1280x720 (720p)' },
  { value: '1600x1080', title: '1600x1080 (1K)' },
  { value: '1920x1080', title: '1920x1080 (1K)' },
  { value: '2560x1440', title: '2560x1440 (2K)' },
  { value: '2844x1600', title: '2844x1600 (2.8K)' },
  { value: '2388x1668', title: '2388x1668 (2.4K)' },
  { value: '3840x2160', title: '3840x2160 (4K)' },
  { value: '7680x4320', title: '7680x4320 (8K)' },
];

const FFMPEG_PRESETS = [
  { value: 'veryfast', title: 'VeryFast' },
  { value: 'faster', title: 'Faster' },
  { value: 'fast', title: 'Fast' },
  { value: 'medium', title: 'Medium' },
  { value: 'slow', title: 'Slow' },
  { value: 'slower', title: 'Slower' },
  { value: 'veryslow', title: 'VerySlow' },
];

const VIDEO_FORMAT = [
  { value: 'mp4', title: 'MP4' },
  { value: 'mov', title: 'MOV' },
];
const VIDEO_CODECS = [
  { value: 'h264', title: 'H.264' },
  { value: 'hevc', title: 'HEVC' },
  { value: 'av1', title: 'AV1-Experimental' },
];
const ENCODERS = computed(() => [
  { value: 'auto', title: t('encoder-auto') },
  { value: 'nvenc', title: t('encoder-nvenc') },
  { value: 'qsv', title: t('encoder-qsv') },
  { value: 'amf', title: t('encoder-amf') },
  { value: 'vulkan', title: t('encoder-vulkan') },
  { value: 'dx12', title: t('encoder-dx12') },
  { value: 'cpu', title: t('encoder-cpu') },
]);
const AUDIO_FORMATS = [
  { value: 'flac', title: 'FLAC' },
  { value: 'mp3', title: 'MP3' },
  { value: 'aac', title: 'AAC' },
  { value: 'opus', title: 'Opus' },
  { value: 'wav', title: 'WAV' },
];
const AUDIO_BITS = [16, 24, 32];
const SAMPLE_RATES = [44100, 48000, 96000, 192000, 384000];
const STD_CHALLENGE_COLORS = ['white', 'green', 'blue', 'red', 'golden', 'rainbow'];

const form = ref<HTMLFormElement>();

const categories = [
  { key: 'preset', icon: 'mdui-icon-save--outlined', activeIcon: 'mdui-icon-save' },
  { key: 'output', icon: 'mdui-icon-videocam--outlined', activeIcon: 'mdui-icon-videocam' },
  { key: 'recording', icon: 'mdui-icon-music-note--outlined', activeIcon: 'mdui-icon-music-note' },
  { key: 'game', icon: 'mdui-icon-sports-esports--outlined', activeIcon: 'mdui-icon-sports-esports' },
  { key: 'graphics', icon: 'mdui-icon-palette--outlined', activeIcon: 'mdui-icon-palette' },
  { key: 'player', icon: 'mdui-icon-person--outlined', activeIcon: 'mdui-icon-person' },
  { key: 'debug', icon: 'mdui-icon-bug-report--outlined', activeIcon: 'mdui-icon-bug-report' },
] as const;

const activeCategory = ref<(typeof categories)[number]['key']>('output');
const activeIndex = computed(() => categories.findIndex((c) => c.key === activeCategory.value));

const search = ref('');

function applySearch() {
  const needle = search.value.trim().toLowerCase();
  const card = form.value?.querySelector<HTMLElement>('.category-card.is-active');
  if (!card) return;
  card.querySelectorAll<HTMLElement>('.settings-section').forEach((section) => {
    const title = section.querySelector('.section-title')?.textContent?.toLowerCase() ?? '';
    const whole = title.includes(needle);
    let hits = 0;
    section.querySelectorAll<HTMLElement>('.setting-line, .switch-grid > *, .chip-row').forEach((row) => {
      const match = whole || (row.textContent ?? '').toLowerCase().includes(needle);
      row.classList.toggle('is-hidden', !match);
      if (match) hits += 1;
    });
    section.classList.toggle('is-hidden', hits === 0);
  });
}

watch([search, activeCategory], applySearch, { flush: 'post' });

// Forward turns peel sheets outward and tuck them behind the stack.
// Backward turns uncurl sheets from behind the clicked edge onto the front.
const SINGLE_TURN_DURATION = 340;
type CategoryKey = (typeof categories)[number]['key'];
type TurnOrigin = { side: 'top' | 'right'; x: number; y: number };
type TurningSheet = {
  key: CategoryKey;
  page: HTMLElement;
  delay: number;
  startOffset: { x: number; y: number };
};

const turningKeys = ref<CategoryKey[]>([]);
const underlayKey = ref<CategoryKey | null>(null);
const turnDirection = ref<1 | -1>(1);
const turnDuration = ref(SINGLE_TURN_DURATION);
const turnOrigin = ref<TurnOrigin>();
let queuedOrigin: TurnOrigin | undefined;
const queuedCategory = ref<CategoryKey | null>(null);
const turningPages = shallowRef<TurningSheet[]>([]);
const finishedPages = new Set<CategoryKey>();
const reducedMotion = ref(false);
const isTurning = computed(() => turningKeys.value.length > 0);
const railActive = computed(() => queuedCategory.value ?? activeCategory.value);
let turnTimer: number | undefined;
let motionQuery: MediaQueryList | undefined;

function cardClasses(key: string) {
  const isUnderlay = underlayKey.value === key;
  return {
    'is-active': activeCategory.value === key,
    'is-turning-sheet': turningKeys.value.includes(key as CategoryKey),
    'is-underlay': isUnderlay,
    'is-emerging': isUnderlay && turnDirection.value > 0,
    'is-receding': isUnderlay && turnDirection.value < 0,
  };
}

function selectCategory(key: CategoryKey, origin?: TurnOrigin) {
  if (isTurning.value) {
    // Coalesce rapid clicks and fast-forward the active turn instead of dropping input.
    queuedCategory.value = key === activeCategory.value ? null : key;
    queuedOrigin = origin;
    return;
  }
  if (key === activeCategory.value) return;

  const from = activeIndex.value;
  const to = categories.findIndex((cat) => cat.key === key);
  const direction: 1 | -1 = to > from ? 1 : -1;
  const count = Math.abs(to - from);
  const cards = form.value?.querySelectorAll<HTMLElement>('.category-card');

  // Keep at most two representative sheets, ordered outermost to innermost,
  // so long jumps take the same time and rendering budget as adjacent turns.
  const indices = direction > 0 ? [from, from + 1] : [to, from - 1];
  if (count === 1) indices.length = 1;
  const stagger = count > 1 ? 32 : 0;
  const sheetDuration = SINGLE_TURN_DURATION;
  const crossed: TurningSheet[] = indices.map((index, i) => {
    const page = cards?.[index];
    const transform = page ? new DOMMatrixReadOnly(getComputedStyle(page).transform) : new DOMMatrixReadOnly();
    const delay = direction > 0 ? i * stagger : (indices.length - 1 - i) * stagger;
    return { key: categories[index].key, page, delay, startOffset: { x: transform.m41, y: transform.m42 } };
  }).filter((sheet): sheet is TurningSheet => Boolean(sheet.page));

  // Read computed transforms before changing classes or the hover target.
  window.clearTimeout(peekTimer);
  peekTimer = undefined;
  hit.value = null;
  activeCategory.value = key;
  if (reducedMotion.value || !crossed.length) return;

  turnDirection.value = direction;
  turnDuration.value = sheetDuration;
  turnOrigin.value = origin;
  turningPages.value = crossed;
  finishedPages.clear();
  turningKeys.value = crossed.map((sheet) => sheet.key);
  // Forward reveals the destination. Backward keeps the source anchored
  // underneath the returning sheets, then fans it back on completion.
  underlayKey.value = direction > 0 ? key : categories[from].key;

  // The curl normally completes the turn; this also releases a hidden webview
  // whose animation frames have been suspended.
  const totalDuration = sheetDuration + (crossed.length - 1) * stagger;
  turnTimer = window.setTimeout(finishPageTurn, totalDuration + 180);
}

function finishPageTurn() {
  window.clearTimeout(turnTimer);
  turnTimer = undefined;
  turningKeys.value = [];
  underlayKey.value = null;
  turningPages.value = [];
  finishedPages.clear();
  const next = queuedCategory.value;
  const origin = queuedOrigin;
  queuedCategory.value = null;
  queuedOrigin = undefined;
  if (next) {
    // Flush the previous animation classes before starting another turn.
    void nextTick(() => {
      if (form.value?.isConnected) selectCategory(next, origin);
    });
  }
}

function onPageTurnFinish(key: CategoryKey) {
  finishedPages.add(key);
  if (finishedPages.size === turningPages.value.length) finishPageTurn();
}

function onMotionPreferenceChange(event: MediaQueryListEvent) {
  reducedMotion.value = event.matches;
  if (event.matches) {
    window.clearTimeout(peekTimer);
    peekTimer = undefined;
    hit.value = null;
    if (isTurning.value) finishPageTurn();
    updateIndicator();
  }
}

function cardDepth(key: string) {
  const index = categories.findIndex((c) => c.key === key);
  const active = activeIndex.value;
  const distance = index < 0 || active < 0 ? 0 : Math.abs(index - active);
  const depth = Math.min(FAN_LAYERS, distance);
  const owns = stripOwner(depth) === index;

  const turningIndex = turningKeys.value.indexOf(key as CategoryKey);
  if (turningIndex >= 0) {
    // PageCurl owns the transform until its cleanup and the next depth update.
    return {
      zIndex: 600 + (turningKeys.value.length - turningIndex) * 2,
    };
  }

  if (key === underlayKey.value) {
    // Stay anchored within [0, width] so turning sheets never intersect a protruding right rim;
    // subtle depth breathing runs via CSS keyframes (`.is-emerging` / `.is-receding`).
    return {
      zIndex: 500,
      '--turn-duration': `${turnDuration.value}ms`,
    };
  }

  if (depth === 0) return { zIndex: (40 - distance) * 10 };

  const spacing = fanSpacing.value;
  const isTarget = peek.value !== null && owns && depth === peekStrip.value;
  const nudgeX = isTarget && peek.value === 'right' ? 3 : 0;
  const nudgeY = isTarget && peek.value === 'top' ? 3 : 0;
  return {
    zIndex: (40 - distance) * 10 + (owns ? 1 : 0),
    transform: `translate3d(${depth * spacing.x + nudgeX}px, ${-(depth * spacing.y + nudgeY)}px, 0)`,
    // A peek answers fast; a flip started from the rim is already in motion.
    transitionDuration: PEEK_DURATION,
    // Names arrive from the front backwards, in the order the sheets are stacked.
    '--tab-delay': `${(depth - 1) * TAB_STAGGER}ms`,
  };
}

const CARD_MIN_WIDTH = 420;
/* A form is read, not scanned: past this the sheet only stretches its own fields
   and the two groups per row drift apart. */
const CARD_MAX_WIDTH = 1180;

/**
 * The pane, tracked because the sheet *is* the page — it spends everything the
 * pane can give, rather than a share of the window. A window share was measured
 * against the rail as well, so a narrow window (800px, where the rail is a third
 * of the width) left the card floating in a pane twice its size.
 */
const paneEl = ref<HTMLElement>();
const paneWidth = ref(0);

type PeekSide = 'top' | 'right';

const FAN_STEP = 8;                              // offset per sheet, at rest
const FAN_LAYERS = 3;                            // sheets that fan out
const FAN_GUTTER = FAN_STEP * FAN_LAYERS + 2;    // the rim, plus its hairline
const PEEK_SPREAD = 14;                          // offset per sheet, peeked
const RIM_REACH = PEEK_SPREAD * FAN_LAYERS;      // how wide the open band is
const PEEK_DURATION = '150ms';
const TAB_STAGGER = 25;
const PEEK_LEAVE_DELAY = 60;
const PEEK_HYSTERESIS = 4;
let peekTimer: number | undefined;

/** The fan's rim takes its own slice of the pane; the front sheet fills the rest. */
const cardWidth = computed(() => Math.max(CARD_MIN_WIDTH, Math.min(paneWidth.value - FAN_GUTTER, CARD_MAX_WIDTH)));

const stackEl = ref<HTMLElement>();

type RimHit = { side: PeekSide; strip: number };
const hit = ref<RimHit | null>(null);
const peek = computed(() => hit.value?.side ?? null);
const peekStrip = computed(() => hit.value?.strip ?? 1);

const fanSpacing = computed(() => ({
  x: peek.value === 'right' ? PEEK_SPREAD : FAN_STEP,
  y: peek.value === 'top' ? PEEK_SPREAD : FAN_STEP,
}));

/** Strip `d` owns `[(d - 1) * PEEK_SPREAD, d * PEEK_SPREAD)` out past the front sheet. */
const stripAt = (out: number) => Math.min(FAN_LAYERS, 1 + Math.floor(out / PEEK_SPREAD));

function rimAt(e: PointerEvent | MouseEvent, sticky = false): RimHit | null {
  const stack = stackEl.value;
  if (!stack || (e.target as HTMLElement | null)?.closest('.category-card')) return null;

  const box = stack.getBoundingClientRect();
  const right = e.clientX - (box.right - FAN_GUTTER);
  const top = box.top + FAN_GUTTER - e.clientY;
  const tolerance = sticky ? PEEK_HYSTERESIS : 0;
  const candidates: { side: PeekSide; distance: number; within: boolean }[] = [
    { side: 'right', distance: right, within: e.clientY >= box.top - tolerance && e.clientY <= box.bottom + tolerance },
    { side: 'top', distance: top, within: e.clientX >= box.left - tolerance && e.clientX <= box.right + tolerance },
  ];
  const eligible = candidates.filter((candidate) => candidate.within && candidate.distance >= -tolerance && candidate.distance <= RIM_REACH + tolerance);
  const candidate = eligible.find((candidate) => sticky && candidate.side === hit.value?.side) ?? eligible[0];
  if (candidate) {
    const previous = hit.value;
    let strip = stripAt(Math.max(0, candidate.distance));
    if (sticky && previous?.side === candidate.side) {
      const lower = (previous.strip - 1) * PEEK_SPREAD - PEEK_HYSTERESIS;
      const upper = previous.strip * PEEK_SPREAD + PEEK_HYSTERESIS;
      if (candidate.distance >= lower && candidate.distance <= upper) strip = previous.strip;
    }
    return { side: candidate.side, strip };
  }
  return null;
}

function stripOwner(d: number) {
  const active = activeIndex.value;
  if (active < 0) return -1;
  const forward = (active + d) % categories.length;
  return forward > active ? forward : (active - d + categories.length) % categories.length;
}

const peekTarget = computed(() => {
  const index = hit.value ? stripOwner(peekStrip.value) : -1;
  return index < 0 ? null : categories[index].key;
});

function sheetTab(key: string) {
  const index = categories.findIndex((c) => c.key === key);
  const active = activeIndex.value;
  if (!hit.value || index < 0 || active < 0) return {};
  if (index === active) return { 'is-shown': true };
  const d = Math.min(FAN_LAYERS, Math.abs(index - active));
  if (stripOwner(d) !== index) return {};
  return { 'is-shown': true, 'is-peek-target': d === peekStrip.value };
}

function onPanePointerMove(e: PointerEvent) {
  if (e.pointerType === 'touch') {
    window.clearTimeout(peekTimer);
    peekTimer = undefined;
    hit.value = null;
    return;
  }
  if (isTurning.value || reducedMotion.value) return;
  const next = rimAt(e, true);
  if (!next) {
    onPanePointerLeave();
    return;
  }
  window.clearTimeout(peekTimer);
  peekTimer = undefined;
  const cur = hit.value;
  if (next?.side !== cur?.side || next?.strip !== cur?.strip) hit.value = next;
}

function onPanePointerLeave() {
  if (peekTimer !== undefined) return;
  peekTimer = window.setTimeout(() => {
    hit.value = null;
    peekTimer = undefined;
  }, PEEK_LEAVE_DELAY);
}

function onStackClick(e: MouseEvent) {
  if (isTurning.value) return;
  const rim = rimAt(e);
  if (!rim) return;
  if (rim.side !== hit.value?.side || rim.strip !== hit.value?.strip) hit.value = rim;
  const index = stripOwner(rim.strip);
  const card = form.value?.querySelector<HTMLElement>('.category-card.is-active');
  if (index >= 0 && card) {
    const box = card.getBoundingClientRect();
    selectCategory(categories[index].key, {
      side: rim.side,
      x: Math.min(1, Math.max(0, (e.clientX - box.left) / box.width)),
      y: Math.min(1, Math.max(0, (e.clientY - box.top) / box.height)),
    });
  }
}

/** The stack's box, and the pane's cursor — the band reaches past that box. */
const stackStyle = computed(() => ({
  width: `${cardWidth.value + FAN_GUTTER}px`,
  '--fan-gutter': `${FAN_GUTTER}px`,
}));
const paneStyle = computed(() => ({ cursor: hit.value ? 'pointer' : undefined }));

const railEl = ref<HTMLElement>();
const indicatorEl = ref<HTMLElement>();
const railItemEls = new Map<string, HTMLElement>();
const indicator = reactive({ x: 0, y: 0, width: 0, height: 0 });
const indicatorPosition = { x: 0, y: 0 };
let indicatorVelocity = { x: 0, y: 0 };
let indicatorFrame = 0;
let indicatorTime: number | undefined;
/** Gates the movement transition, so the first measurement snaps into place. */
const indicatorReady = ref(false);

let railObserver: ResizeObserver | undefined;
let paneObserver: ResizeObserver | undefined;
const railTimers: number[] = [];

function setRailItemRef(key: string) {
  return (el: unknown) => {
    if (el instanceof HTMLElement) {
      railItemEls.set(key, el);
      railObserver?.observe(el);
    } else {
      railItemEls.delete(key);
    }
  };
}

function setIndicatorPosition(x: number, y: number) {
  indicatorPosition.x = x;
  indicatorPosition.y = y;
  // Keep per-frame motion local to this element instead of re-rendering the form.
  indicatorEl.value?.style.setProperty('transform', `translate3d(${x}px, ${y}px, 0)`);
}

function updateIndicator() {
  const el = railItemEls.get(railActive.value);
  if (!el || el.offsetWidth === 0) return;
  indicator.x = el.offsetLeft;
  indicator.y = el.offsetTop;
  indicator.width = el.offsetWidth;
  indicator.height = el.offsetHeight;
  if (!indicatorReady.value || reducedMotion.value) {
    cancelAnimationFrame(indicatorFrame);
    indicatorFrame = 0;
    indicatorTime = undefined;
    setIndicatorPosition(indicator.x, indicator.y);
    indicatorVelocity = { x: 0, y: 0 };
  } else if (!indicatorFrame) {
    indicatorTime = undefined;
    indicatorFrame = requestAnimationFrame(animateIndicator);
  }
}

function animateIndicator(time: number) {
  const seconds = indicatorTime === undefined ? 0 : Math.min(0.064, (time - indicatorTime) / 1000);
  indicatorTime = time;
  const x = advanceSpring({ position: indicatorPosition.x, velocity: indicatorVelocity.x }, indicator.x, seconds);
  const y = advanceSpring({ position: indicatorPosition.y, velocity: indicatorVelocity.y }, indicator.y, seconds);
  indicatorVelocity = { x: x.velocity, y: y.velocity };
  const settled = Math.abs(x.position - indicator.x) + Math.abs(y.position - indicator.y) < 0.05
    && Math.abs(x.velocity) + Math.abs(y.velocity) < 0.5;
  if (settled) {
    setIndicatorPosition(indicator.x, indicator.y);
    indicatorFrame = 0;
    indicatorTime = undefined;
    return;
  }
  setIndicatorPosition(x.position, y.position);
  indicatorFrame = requestAnimationFrame(animateIndicator);
}

const indicatorStyle = computed(() => ({
  width: `${indicator.width}px`,
  height: `${indicator.height}px`,
}));

function settleIndicator() {
  updateIndicator();
  requestAnimationFrame(() => {
    updateIndicator();
    requestAnimationFrame(updateIndicator);
  });
}

watch(railActive, () => void nextTick(settleIndicator));

onMounted(() => {
  motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
  reducedMotion.value = motionQuery.matches;
  motionQuery.addEventListener('change', onMotionPreferenceChange);
  /* The pane is measured rather than derived from the window: the rail's width
     follows the locale's labels, so only the pane knows what the sheet may spend.
     `contentRect` is read before paint, so the card never shows at its fallback
     width first. */
  paneObserver = new ResizeObserver(([entry]) => {
    if (entry) paneWidth.value = entry.contentRect.width;
  });
  if (paneEl.value) paneObserver.observe(paneEl.value);

  railObserver = new ResizeObserver(() => updateIndicator());
  if (railEl.value) railObserver.observe(railEl.value);
  for (const el of railItemEls.values()) railObserver.observe(el);

  settleIndicator();
  void document.fonts?.ready.then(updateIndicator);
  requestAnimationFrame(() => {
    indicatorReady.value = true;
  });

  window.addEventListener('resize', settleIndicator);
  railTimers.push(window.setTimeout(settleIndicator, 100), window.setTimeout(settleIndicator, 400));
});

onUnmounted(() => {
  window.removeEventListener('resize', settleIndicator);
  for (const id of railTimers) window.clearTimeout(id);
  railTimers.length = 0;
  window.clearTimeout(turnTimer);
  window.clearTimeout(peekTimer);
  cancelAnimationFrame(indicatorFrame);
  motionQuery?.removeEventListener('change', onMotionPreferenceChange);
  railObserver?.disconnect();
  railObserver = undefined;
  paneObserver?.disconnect();
  paneObserver = undefined;
});

const resolution = ref('1920x1080');
const customResolution = ref(false);
const resolutionItems = computed(() => [...RESOLUTIONS, { value: 'custom', title: t('resolution-custom') }]);
const resolutionSelection = computed({
  get: () => (customResolution.value ? 'custom' : resolution.value),
  set: (value: unknown) => {
    customResolution.value = value === 'custom';
    if (!customResolution.value) resolution.value = String(value);
  },
});
const resolutionDimensions = computed(() => {
  const match = resolution.value.trim().match(/^([1-9]\d*)\s*[xX×]\s*([1-9]\d*)$/);
  if (!match) return null;
  const width = Number(match[1]);
  const height = Number(match[2]);
  // RenderConfig stores each dimension as a Rust u32.
  if (width > 0xffffffff || height > 0xffffffff) return null;
  return [width, height] as const;
});
const fps = ref('60');
const sampleCount = ref(1);
const FALLBACK_MSAA_COUNTS = [1, 2, 4, 8];
const msaaCounts = ref(FALLBACK_MSAA_COUNTS);

const msaaItems = computed(() =>
  msaaCounts.value.map((samples) => ({
    title: samples === 1 ? t('sample-count-off') : `${samples}x`,
    value: samples,
  })),
);

function clampSampleCount(samples: number) {
  const usable = msaaCounts.value.filter((n) => n <= samples);
  return usable.length ? usable[usable.length - 1] : 1;
}

/* The adapter name this probe also returns is printed on the settings page, so this
   view only takes the ladder and leaves the card behind: `getMsaaSupport` caches the
   one probe both views share. */
async function updateMsaaSupport() {
  const support = await getMsaaSupport();
  if (support?.counts.length) {
    msaaCounts.value = support.counts;
    sampleCount.value = clampSampleCount(sampleCount.value);
  }
}
updateMsaaSupport();
const videoCodec = ref('h264');
const encoder = ref('auto');
const ffmpegPreset = ref('medium');

const bitrateControl = ref('CRF');
const bitrate = ref('28');
const hwAccel = ref(true);
const multiGpu = ref(false);
const fxaa = ref(false);
const ffmpegThread = ref(false);
const audioFormat = ref('flac');
const audioBit = ref<number | undefined>(undefined);
const targetAudio = ref(48000);
const volumeMusic = ref(1);
const volumeSfx = ref(1);
const bufferSize = ref(256);
const combo = ref('AUTOPLAY');
const watermark = ref('');
const endingLength = ref('-2.0');
const chartRatio = ref(1.0);
const noteSpeedFactor = ref(1.0);
const background = ref(false);
const bar = ref(false);
const noteScale = ref(1);
const doubleHint = ref(true);
const aggressive = ref(false);
const disableParticle = ref(false);
const disableEffect = ref(false);
const render = ref<string[]>([]);
const DEFAULT_RENDER_LIST = ['Judge Line', 'Score', 'Combo', 'Level', 'Name', 'Progress', 'Percent', 'Time', 'Pause'];
const renderList = ref(t('render-list').split(',').length === 9 ? t('render-list').split(',') : DEFAULT_RENDER_LIST);
const scoreAim = ref(false);

const playerAvatar = ref<string>();
const playerName = ref('');
const playerRks = ref('15.0');
const challengeRank = ref('45');
const challengeColor = ref(t('challenge-colors').split(',')[4]);
const challengeColors = computed(() => t('challenge-colors').split(','));
const chartDebug = ref(false);
const flidX = ref(false);
const handSplit = ref(false);
const disableLoading = ref(false);

/** `<v-img>` used the raw path, which the webview cannot load — Tauri needs an asset URL. */
const avatarUrl = computed(() => {
  if (!playerAvatar.value) return '';
  try {
    return convertFileSrc(playerAvatar.value);
  } catch {
    return '';
  }
});

let applyingConfig = false;
const videoFormat = ref('mp4');
const video = ref(false);
const VIDEO_INCOMPATIBLE_AUDIO = ['flac', 'opus'];
function videoAudioErrorKey(audio: string) {
  return audio === 'flac' ? 'video-format-flac-error' : 'video-format-opus-error';
}
watch([audioFormat, video], ([newAudio, newVideo]) => {
  if (newVideo && VIDEO_INCOMPATIBLE_AUDIO.includes(newAudio)) {
    video.value = false;
    videoFormat.value = 'mp4';
    toast(t(videoAudioErrorKey(newAudio)), 'error');
  }
});
watch(videoFormat, (val) => {
  if (val === 'mov' && VIDEO_INCOMPATIBLE_AUDIO.includes(audioFormat.value)) {
    videoFormat.value = 'mp4';
    if (!applyingConfig) toast(t(videoAudioErrorKey(audioFormat.value)), 'error');
    return;
  }
  video.value = val === 'mov';
});

const SAMPLE_RATE_LIMIT: Record<string, number> = { mp3: 48000, opus: 48000, aac: 96000 };
const sampleRateItems = computed(() => {
  const max = SAMPLE_RATE_LIMIT[audioFormat.value] ?? Infinity;
  return SAMPLE_RATES.filter((rate) => rate <= max);
});
watch(audioFormat, (format) => {
  const max = SAMPLE_RATE_LIMIT[format] ?? Infinity;
  if (targetAudio.value > max) targetAudio.value = 48000;
});

const VULKAN_CODEC = 'h264';
const BUILTIN_VULKAN_CODECS = ['h264', 'hevc'];

function parseBitrateBps(raw: string): number | null {
  const s = raw.trim().toLowerCase().replace(/\s+/g, '');
  if (!s) return null;
  let num = s;
  let mult = 1;
  if (s.endsWith('kbps')) {
    num = s.slice(0, -4);
    mult = 1e3;
  } else if (s.endsWith('mbps')) {
    num = s.slice(0, -4);
    mult = 1e6;
  } else if (s.endsWith('k')) {
    num = s.slice(0, -1);
    mult = 1e3;
  } else if (s.endsWith('m')) {
    num = s.slice(0, -1);
    mult = 1e6;
  }
  const n = Number(num);
  return Number.isFinite(n) && n > 0 ? n * mult : null;
}

/** Keep in sync with `encoder_qp()` in src-tauri/src/render.rs. */
function resolveVulkanQp(control: string, bitrate: string, width: number, height: number, fps: number): number {
  if (control.toUpperCase() === 'CBR') {
    const bps = parseBitrateBps(bitrate);
    if (!bps) return 28;
    const bpp = bps / Math.max(width * height * Math.max(fps, 1), 1);
    return Math.min(51, Math.max(1, Math.round(28 - 6 * Math.log2(bpp / 0.04))));
  }
  const raw = bitrate.trim();
  const crf = Number(raw);
  return Math.min(51, Math.max(1, Math.round(raw && Number.isFinite(crf) ? crf : 28)));
}

const vulkanEligible = computed(
  () =>
    hwAccel.value &&
    ((BUILTIN_VULKAN_CODECS.includes(videoCodec.value) && (encoder.value === 'auto' || encoder.value === 'vulkan')) || (videoCodec.value === 'av1' && encoder.value === 'vulkan')),
);

// Auto also prefers the built-in Vulkan encoder for H.264/HEVC, so the QP-only
// controls apply to both Auto and explicit Vulkan.
const vulkanControls = computed(() => vulkanEligible.value);
const dx12Controls = computed(() => hwAccel.value && encoder.value === 'dx12');
// The built-in H.264/HEVC sessions support constant QP only. AV1 supports CBR.
const vulkanQpOnly = computed(() => vulkanControls.value && BUILTIN_VULKAN_CODECS.includes(videoCodec.value));
const bitrateControls = computed(() => [
  // Keep CRF as the stored value for compatibility with existing presets and the backend.
  { value: 'CRF', title: vulkanControls.value || dx12Controls.value ? 'QP' : 'CRF' },
  ...(!vulkanQpOnly.value ? [{ value: 'CBR', title: 'CBR' }] : []),
]);
const bitrateLabel = computed(() =>
  bitrateControl.value === 'CBR' ? t('bitrate') : vulkanControls.value || dx12Controls.value ? 'QP' : 'CRF',
);
const qualityMin = computed(() => (vulkanControls.value || dx12Controls.value ? 1 : 0));
const qualityMax = computed(() =>
  !vulkanControls.value && !dx12Controls.value && videoCodec.value === 'av1' ? 63 : 51,
);

const MULTI_GPU_CODECS = ['h264', 'hevc'];
const H264_MAX_EXTENT = 4096;
const h264OversizeHint = computed(() => {
  const dims = resolutionDimensions.value;
  return (
    hwAccel.value &&
    encoder.value !== 'cpu' &&
    videoCodec.value === 'h264' &&
    !!dims &&
    (dims[0] > H264_MAX_EXTENT || dims[1] > H264_MAX_EXTENT)
  );
});
const multiGpuEligible = computed(
  () =>
    hwAccel.value &&
    MULTI_GPU_CODECS.includes(videoCodec.value) &&
    (encoder.value === 'auto' || encoder.value === 'vulkan'),
);
watch(multiGpuEligible, (ok) => {
  if (!ok) multiGpu.value = false;
});

const effectiveEncoder = computed(() => (hwAccel.value ? encoder.value : 'cpu'));
const encoderSelection = computed({
  get: () => effectiveEncoder.value,
  set: (value: unknown) => {
    // Ignore echoes while the select is disabled (it displays the forced CPU entry).
    if (!hwAccel.value) return;
    encoder.value = String(value);
  },
});

/* Cross-codec CRF equivalence anchors at comparable perceived quality, from
 * published x264 / x265 / SVT-AV1 comparison tables:
 *   x264 18 ≈ x265 22 ≈ SVT-AV1 28
 *   x264 23 ≈ x265 28 ≈ SVT-AV1 35
 *   x264 28 ≈ x265 32 ≈ SVT-AV1 45
 * Interpolate between anchors and extrapolate with the nearest segment.
 * These are starting points; actual rates vary with content and preset. */
type CrfAnchor = readonly [number, number];
const H264_TO_HEVC_CRF: readonly CrfAnchor[] = [
  [18, 22],
  [23, 28],
  [28, 32],
];
const H264_TO_AV1_CRF: readonly CrfAnchor[] = [
  [18, 28],
  [23, 35],
  [28, 45],
];
const HEVC_TO_H264_CRF: readonly CrfAnchor[] = H264_TO_HEVC_CRF.map(([a, b]) => [b, a]);
const AV1_TO_H264_CRF: readonly CrfAnchor[] = H264_TO_AV1_CRF.map(([a, b]) => [b, a]);
// Approximate bitrate ratio versus H.264 at equal quality (HEVC ~0.8, AV1 ~0.58).
const CODEC_BITRATE_RATIO: Record<string, number> = { h264: 1, hevc: 0.8, av1: 0.58 };

function piecewiseLinear(points: readonly CrfAnchor[], x: number): number {
  if (points.length === 0) return x;
  if (points.length === 1) return points[0][1];
  let i = 0;
  while (i < points.length - 2 && x > points[i + 1][0]) i++;
  const [x0, y0] = points[i];
  const [x1, y1] = points[i + 1];
  return x1 === x0 ? y0 : y0 + ((x - x0) * (y1 - y0)) / (x1 - x0);
}

function codecToH264Crf(codec: string, value: number): number {
  if (codec === 'hevc') return piecewiseLinear(HEVC_TO_H264_CRF, value);
  if (codec === 'av1') return piecewiseLinear(AV1_TO_H264_CRF, value);
  return value;
}

function h264CrfToCodec(codec: string, value: number): number {
  if (codec === 'hevc') return piecewiseLinear(H264_TO_HEVC_CRF, value);
  if (codec === 'av1') return piecewiseLinear(H264_TO_AV1_CRF, value);
  return value;
}

function codecBitrateRatio(codec: string): number {
  return CODEC_BITRATE_RATIO[codec] ?? 1;
}

/** CRF in `codec`'s scale -> approximate equivalent video bitrate in kbps. */
function qualityToBitrate(codec: string, quality: number, pixels: number): number {
  const h264 = codecToH264Crf(codec, quality);
  return (pixels * 0.04 * codecBitrateRatio(codec) * 2 ** ((28 - h264) / 6)) / 1000;
}

/** Bitrate estimate in kbps -> CRF in `codec`'s scale. */
function bitrateToQuality(codec: string, kbps: number, pixels: number): number {
  const bpp = (kbps * 1000) / Math.max(pixels, 1) / (0.04 * codecBitrateRatio(codec));
  const h264 = 28 - 6 * Math.log2(Math.max(bpp, 1e-9));
  return h264CrfToCodec(codec, h264);
}

// Display CBR in kbps, while keeping the ffmpeg-compatible value in RenderConfig.
const bitrateInput = computed({
  get: () => {
    if (bitrateControl.value !== 'CBR') return bitrate.value;
    const bps = parseBitrateBps(bitrate.value);
    return bps === null ? '' : String(bps / 1000);
  },
  set: (value: string | number) => {
    const raw = String(value).trim();
    bitrate.value = bitrateControl.value === 'CBR' && raw ? `${raw}k` : raw;
  },
});

function setBitrateControl(value: unknown) {
  const next = value === 'CBR' && !vulkanQpOnly.value ? 'CBR' : 'CRF';
  if (next === bitrateControl.value) return;
  const [width, height] = resolutionDimensions.value ?? [1920, 1080];
  const pixels = Math.max(width * height * Math.max(Number(fps.value) || 60, 1), 1);
  // Built-in Vulkan paths use a QP field rather than codec CRF scales, so keep
  // the plain H.264-style bpp estimate for them.
  const codec = vulkanControls.value ? 'h264' : videoCodec.value;
  if (next === 'CBR') {
    const raw = bitrate.value.trim();
    const quality = raw && Number.isFinite(Number(raw)) ? Number(raw) : 28;
    const kbps = qualityToBitrate(codec, quality, pixels);
    bitrate.value = `${Math.max(1, Math.round(kbps))}k`;
  } else {
    const bps = parseBitrateBps(bitrate.value);
    const quality = bps === null ? 28 : bitrateToQuality(codec, bps / 1000, pixels);
    bitrate.value = String(Math.min(qualityMax.value, Math.max(qualityMin.value, Math.round(quality))));
  }
  bitrateControl.value = next;
}

/** Keep the same effective quality when switching codecs: CRF goes through
 * the equivalence anchors above, while CBR scales the target bitrate by the
 * codec efficiency ratio. */
watch(videoCodec, (codec, previous) => {
  if (applyingConfig || !previous || codec === previous) return;
  if (vulkanControls.value) return;
  if (bitrateControl.value === 'CBR') {
    const bps = parseBitrateBps(bitrate.value);
    if (bps === null) return;
    const scaled = (bps * codecBitrateRatio(codec)) / codecBitrateRatio(previous);
    bitrate.value = `${Math.max(1, Math.round(scaled / 1000))}k`;
    return;
  }
  const raw = String(bitrate.value).trim();
  const value = Number(raw);
  if (!raw || !Number.isFinite(value)) return;
  const converted = h264CrfToCodec(codec, codecToH264Crf(previous, value));
  bitrate.value = String(Math.min(qualityMax.value, Math.max(qualityMin.value, Math.round(converted))));
});

watch(vulkanQpOnly, (qpOnly) => {
  if (qpOnly) setBitrateControl('CRF');
});

/** Normalize the existing encoder controls into the values the backend reads. */
function resolveEncoderParams(width: number, height: number) {
  const storedControl = bitrateControl.value.toUpperCase() === 'CBR' ? 'CBR' : 'CRF';
  const control = vulkanQpOnly.value ? 'CRF' : storedControl;
  const value =
    vulkanEligible.value && control === 'CRF'
      ? String(resolveVulkanQp(storedControl, bitrate.value, width, height, parseInt(fps.value) || 60))
      : bitrate.value.trim();
  // Keep the user's encoder choice in the saved config even while hardware acceleration
  // is off; the backend ignores hardware encoders then, so re-enabling restores it.
  return { encoder: encoder.value, bitrateControl: control, bitrate: value };
}

const pctLabel = (value: number) => `${Math.round(value * 100)}%`;
const numLabel = (value: number) => value.toFixed(2);

/* A `type` rather than an `interface` so it satisfies `MdSelect`'s `items` prop: TypeScript
   only gives object *literal* types an implicit index signature, never interfaces. */
type Respack = {
  name: string;
  path: string | null;
  index: number;
};
const DEFAULT_RESPACK: Respack = { name: t('respack-default'), path: null, index: 0 };
const respacks = ref([DEFAULT_RESPACK]);
const respack = ref(DEFAULT_RESPACK);
async function updateRespacks() {
  const list = (await invoke('get_respacks')) as { name: string; path: string }[];
  respacks.value = [DEFAULT_RESPACK, ...list.map((obj, i) => ({ name: obj.name, path: obj.path, index: i + 1 }))];
  respack.value = respacks.value.find((x) => x.name === respack.value.name) || respacks.value[0];
}
updateRespacks();

/**
 * The select carries `index`, not the object: the old `<v-select>` had no `item-value`, so
 * Vuetify fell back to the *title* and stored the name string — leaving `respack.path`
 * undefined and silently dropping `resPackPath` from every render.
 */
function onRespackChange(value: unknown) {
  respack.value = respacks.value.find((x) => x.index === Number(value)) ?? respacks.value[0];
}

/* See `Respack`: a `type`, not an `interface`, for `MdSelect`'s `items` prop. */
type Preset = {
  name: string;
  key: string;
  config: RenderConfig;
};
const DEFAULT_PRESET: Preset = {
  name: t('default-preset'),
  key: 'default',
  config: {
    resolution: [1920, 1080],
    ffmpegPreset: 'medium',
    endingLength: -2.0,
    disableLoading: true,
    chartDebug: false,
    flidX: false,
    chartRatio: 1,
    bufferSize: 256,
    fps: 60,
    hardwareAccel: true,
    multiGpu: false,
    videoCodec: 'h264',
    encoder: 'auto',
    bitrateControl: 'CRF',
    bitrate: '28',
    targetAudio: 48000,
    video: false,
    audioBit: undefined,
    audioFormat: 'flac',
    background: false,
    aggressive: false,
    challengeColor: 'golden',
    challengeRank: 45,
    disableEffect: false,
    doubleHint: true,
    fxaa: false,
    noteScale: 1,
    particle: true,
    playerAvatar: null,
    playerName: '',
    playerRks: 1.45,
    sampleCount: 4,
    resPackPath: null,
    speed: 1,
    volumeMusic: 1,
    volumeSfx: 1,
    combo: 'AUTOPLAY',
    watermark: '',
    ffmpegThread: false, // Enabling FFmpeg threads to save memory will actually cause jank.
    showProgressText: false,
    showTimeText: false,
    handSplit: false,
    noteSpeedFactor: 1.0,
    uiLine: true,
    uiScore: true,
    uiCombo: true,
    uiLevel: true,
    uiName: true,
    uiPb: true,
    uiPause: true,
    bar: false,
    scoreAim: false,
  },
};
const presets = ref([DEFAULT_PRESET]);
const preset = ref(DEFAULT_PRESET);

async function updatePresets() {
  const currentKey = preset.value.key;
  const pairs = (await invoke('get_presets')) as Record<string, RenderConfig>;
  presets.value = [
    DEFAULT_PRESET,
    ...Object.keys(pairs)
      .sort()
      .map((key) => ({ name: key, key, config: pairs[key] })),
  ];
  const found = presets.value.find((x) => x.key === currentKey);
  preset.value = found || presets.value[0];
  applyConfig(preset.value.config);
}
updatePresets();

/** Replaces `<v-select return-object>` — the select carries `key`, the object is looked up. */
function onPresetChange(value: unknown) {
  const found = presets.value.find((x) => x.key === String(value));
  if (!found) return;
  preset.value = found;
  applyConfig(found.config);
}

async function chooseAvatar() {
  const file = await open({ filters: [{ name: 'Image', extensions: ['jpg', 'jpeg', 'png', 'webp', 'bmp'] }, anyFilter()] });
  if (file) playerAvatar.value = file as string;
}
async function openRespackFolder() {
  try {
    await invoke('open_respack_folder');
  } catch (e) {
    toastError(e);
  }
}

async function buildConfig(): Promise<RenderConfig | null> {
  const dimensions = resolutionDimensions.value;
  if (!dimensions) {
    toast(t('resolution-invalid'), 'error');
    return null;
  }
  const fpsValue = Number(fps.value);
  if (!Number.isInteger(fpsValue) || fpsValue < 1 || fpsValue > 0xffffffff) {
    toast(t('fps-invalid'), 'error');
    return null;
  }
  if (!validateFields(form.value)) {
    toast(t('has-error'), 'error');
    return null;
  }
  const [w, h] = dimensions;
  const encoderParams = resolveEncoderParams(w, h);
  return {
    resolution: [w, h],
    ffmpegPreset: ffmpegPreset.value || 'medium',
    endingLength: parseFloat(endingLength.value),
    disableLoading: disableLoading.value,
    chartDebug: chartDebug.value,
    flidX: flidX.value,
    chartRatio: chartRatio.value,
    bufferSize: bufferSize.value,
    fps: fpsValue,
    hardwareAccel: hwAccel.value,
    multiGpu: multiGpu.value,
    videoCodec: videoCodec.value,
    encoder: encoderParams.encoder,
    bitrateControl: encoderParams.bitrateControl,
    bitrate: encoderParams.bitrate,
    targetAudio: targetAudio.value,
    background: background.value,
    handSplit: handSplit.value,
    noteSpeedFactor: noteSpeedFactor.value,
    video: video.value,
    audioBit: audioFormat.value === 'wav' ? audioBit.value : undefined,
    audioFormat: audioFormat.value,
    bar: bar.value,
    aggressive: aggressive.value,
    challengeColor: STD_CHALLENGE_COLORS[challengeColors.value.indexOf(challengeColor.value)],
    challengeRank: parseInt(challengeRank.value),
    disableEffect: disableEffect.value,
    doubleHint: doubleHint.value,
    fxaa: fxaa.value,
    noteScale: noteScale.value,
    particle: !disableParticle.value,
    playerAvatar: playerAvatar.value?.length ? playerAvatar.value : null,
    playerName: playerName.value,
    playerRks: parseFloat(playerRks.value),
    sampleCount: clampSampleCount(sampleCount.value),
    resPackPath: respack.value.path,
    speed: 1,
    volumeMusic: volumeMusic.value,
    volumeSfx: volumeSfx.value,
    combo: combo.value,
    watermark: watermark.value,
    ffmpegThread: ffmpegThread.value,
    scoreAim: scoreAim.value,
    uiLine: render.value.includes(renderList.value[0]),
    uiScore: render.value.includes(renderList.value[1]),
    uiCombo: render.value.includes(renderList.value[2]),
    uiLevel: render.value.includes(renderList.value[3]),
    uiName: render.value.includes(renderList.value[4]),
    uiPb: render.value.includes(renderList.value[5]),
    showProgressText: render.value.includes(renderList.value[6]),
    showTimeText: render.value.includes(renderList.value[7]),
    uiPause: render.value.includes(renderList.value[8]),
  };
}

function applyConfig(c: RenderConfig) {
  // Programmatic loads set videoCodec (and then bitrate) together; do not run
  // the interactive codec-switch CRF conversion over a stored preset.
  applyingConfig = true;
  resolution.value = c.resolution.join('x');
  customResolution.value = !RESOLUTIONS.some((item) => item.value === resolution.value);
  ffmpegPreset.value = c.ffmpegPreset || 'medium';
  endingLength.value = String(c.endingLength);
  disableLoading.value = c.disableLoading;
  chartDebug.value = c.chartDebug;
  flidX.value = c.flidX;
  chartRatio.value = c.chartRatio;
  bufferSize.value = c.bufferSize;
  fps.value = String(c.fps);
  hwAccel.value = c.hardwareAccel;
  videoCodec.value = c.videoCodec || VULKAN_CODEC;
  encoder.value = c.encoder || 'auto';
  multiGpu.value = (c.multiGpu ?? false) && multiGpuEligible.value;
  bitrateControl.value = (c.bitrateControl || 'CRF').toUpperCase() === 'CBR' ? 'CBR' : 'CRF';
  bitrate.value = c.bitrate || (bitrateControl.value === 'CBR' ? '5000k' : '28');
  // Normalize legacy Vulkan H.264 CBR presets using the same estimate as the backend.
  if (vulkanQpOnly.value) setBitrateControl('CRF');
  const audio = (c.audioFormat || 'flac').toLowerCase();
  const maxRate = SAMPLE_RATE_LIMIT[audio] ?? Infinity;
  targetAudio.value = c.targetAudio > maxRate ? 48000 : c.targetAudio;
  audioFormat.value = audio;
  const wantVideo = !!c.video && !VIDEO_INCOMPATIBLE_AUDIO.includes(audio);
  videoFormat.value = wantVideo ? 'mov' : 'mp4';
  video.value = wantVideo;
  background.value = c.background ?? false;
  handSplit.value = c.handSplit ?? false;
  noteSpeedFactor.value = c.noteSpeedFactor;
  audioBit.value = c.audioBit;
  aggressive.value = c.aggressive;
  challengeColor.value = challengeColors.value[STD_CHALLENGE_COLORS.indexOf(c.challengeColor)];
  challengeRank.value = String(c.challengeRank);
  disableEffect.value = c.disableEffect;
  doubleHint.value = c.doubleHint;
  fxaa.value = c.fxaa;
  noteScale.value = c.noteScale;
  disableParticle.value = !(c.particle ?? true);
  playerAvatar.value = c.playerAvatar || undefined;
  playerName.value = c.playerName;
  playerRks.value = String(c.playerRks);
  sampleCount.value = clampSampleCount(c.sampleCount || 1);
  respack.value = respacks.value.find((x) => x.path === c.resPackPath) || respacks.value[0];
  volumeMusic.value = c.volumeMusic;
  volumeSfx.value = c.volumeSfx;
  combo.value = c.combo;
  watermark.value = c.watermark;
  bar.value = c.bar ?? false;
  // Accept presets written before the field was renamed (the old key was dropped by serde).
  const legacy = c as RenderConfig & { scoreAmin?: boolean };
  scoreAim.value = legacy.scoreAim ?? legacy.scoreAmin ?? false;
  ffmpegThread.value = c.ffmpegThread ?? false;
  render.value = [];
  const list = renderList.value;
  if ((c.uiLine ?? true) && list[0]) render.value.push(list[0]);
  if ((c.uiScore ?? true) && list[1]) render.value.push(list[1]);
  if ((c.uiCombo ?? true) && list[2]) render.value.push(list[2]);
  if ((c.uiLevel ?? true) && list[3]) render.value.push(list[3]);
  if ((c.uiName ?? true) && list[4]) render.value.push(list[4]);
  if ((c.uiPb ?? true) && list[5]) render.value.push(list[5]);
  if ((c.showProgressText ?? false) && list[6]) render.value.push(list[6]);
  if ((c.showTimeText ?? false) && list[7]) render.value.push(list[7]);
  if ((c.uiPause ?? true) && list[8]) render.value.push(list[8]);
  void nextTick(() => {
    applyingConfig = false;
  });
}
/** `<mdui-chip>` emits `change` on programmatic `selected` updates too; keep it idempotent. */
function onRenderChipChange(item: string, e: Event) {
  const selected = !!(e.target as { selected?: boolean }).selected;
  const has = render.value.includes(item);
  if (selected === has) return;
  render.value = selected ? [...render.value, item] : render.value.filter((x) => x !== item);
}

defineExpose({ buildConfig, applyConfig });

async function createPreset() {
  const config = await buildConfig();
  if (!config) return;
  const name = prompt(t('preset-create-title'));
  if (!name) return;
  if (name === 'default') {
    toast(t('preset-cannot-use-default'), 'error');
    return;
  }
  try {
    await invoke('add_preset', { name, config });
    await updatePresets();
    preset.value = presets.value.find((x) => x.key === name) || presets.value[0];
    toast(t('preset-created'), 'success');
  } catch (e) {
    toastError(e);
  }
}
async function deletePreset(key = preset.value.key) {
  try {
    await invoke('remove_preset', { name: key });
    await updatePresets();
    toast(t('preset-deleted'), 'success');
  } catch (e) {
    toastError(e);
  }
}
async function replacePreset() {
  const config = await buildConfig();
  if (!config) return;
  try {
    await invoke('remove_preset', { name: preset.value.key });
    await invoke('add_preset', { name: preset.value.key, config });
    await updatePresets();
    toast(t('preset-replaced'), 'success');
  } catch (e) {
    toastError(e);
  }
}
</script>

<template>
  <form ref="form" class="config-root" @submit.prevent>
    <!-- ==================================================================
         Category rail.

         The same six destinations, drawn the way the app's own navigation rail
         is drawn: one full-height pill per destination with the icon beside the
         label, the list centred in the rail, and a single indicator that
         travels between rows instead of each row painting its own background.
         That is what makes a selection read as one object moving rather than as
         two rows lighting up.

         This is also why a step page hides the app rail: two rails side by side
         with the same treatment would read as one column that broke in half.
         ================================================================== -->
    <nav ref="railEl" class="config-rail" :aria-label="t('settings')">
      <span ref="indicatorEl" class="rail-indicator" :class="{ 'is-ready': indicatorReady }" :style="indicatorStyle" aria-hidden="true"></span>

      <div class="rail-list">
        <button
          v-for="cat in categories"
          :key="cat.key"
          :ref="setRailItemRef(cat.key)"
          type="button"
          class="rail-item"
          :class="{
            'is-active': railActive === cat.key,
            'is-peek-target': peek !== null && peekTarget === cat.key,
          }"
          :aria-current="railActive === cat.key ? 'page' : undefined"
          @click="selectCategory(cat.key)">
          <span class="rail-item-icon">
            <component :is="cat.icon" class="icon-inactive" />
            <component :is="cat.activeIcon" class="icon-active" />
          </span>
          <span class="rail-item-label">{{ t(`cat.${cat.key}`) }}</span>
        </button>
      </div>
    </nav>

    <div ref="paneEl" class="config-pane" :style="paneStyle" :aria-busy="isTurning" @pointermove="onPanePointerMove" @pointerleave="onPanePointerLeave" @click="onStackClick">
      <div
        ref="stackEl"
        class="stack-area"
        :class="{ 'is-peek-top': peek === 'top', 'is-turning': isTurning }"
        :style="stackStyle">
        <div class="card-stack">
          <PageCurl
            v-for="(sheet, index) in turningPages"
            :key="sheet.key"
            :page="sheet.page"
            :index="index"
            :count="turningPages.length"
            :duration="turnDuration"
            :delay="sheet.delay"
            :direction="turnDirection"
            :start-offset="sheet.startOffset"
            :origin="turnOrigin"
            :fast-forward="queuedCategory !== null"
            @finish="onPageTurnFinish(sheet.key)" />
          <!-- ==================== PRESETS ==================== -->
          <section
            class="category-card"
            :class="cardClasses('preset')"
            :style="cardDepth('preset')"
            :aria-hidden="activeCategory !== 'preset' ? 'true' : undefined"
            :inert="activeCategory !== 'preset' || isTurning">
            <span class="sheet-tab" :class="sheetTab('preset')" aria-hidden="true">
              {{ t('cat.preset') }}
            </span>
            <div class="card-head">
              <h2 class="card-title">{{ t('presets') }}</h2>
            </div>
            <div class="settings-scroll">
              <div class="preset-list">
                <div
                  v-for="item in presets"
                  :key="item.key"
                  class="preset-row"
                  :class="{ 'is-active': item.key === preset.key }"
                  role="button"
                  tabindex="0"
                  @click="onPresetChange(item.key)"
                  @keydown.enter="onPresetChange(item.key)">
                  <mdui-icon-check class="preset-check" aria-hidden="true"></mdui-icon-check>
                  <span class="preset-name">{{ item.name }}</span>
                  <mdui-button-icon v-if="item.key !== 'default'" class="preset-delete" :aria-label="t('preset-delete')" @click.stop="deletePreset(item.key)">
                    <mdui-icon-delete--outlined aria-hidden="true"></mdui-icon-delete--outlined>
                  </mdui-button-icon>
                </div>
              </div>
              <div class="preset-actions">
                <mdui-button variant="outlined" @click="createPreset">
                  <mdui-icon-add slot="icon"></mdui-icon-add>
                  {{ t('preset-new') }}
                </mdui-button>
                <mdui-button variant="outlined" :disabled="preset.key === 'default'" @click="replacePreset">
                  <mdui-icon-save--outlined slot="icon"></mdui-icon-save--outlined>
                  {{ t('preset-save') }}
                </mdui-button>
              </div>
            </div>
          </section>
          <!-- ==================== OUTPUT ==================== -->
          <section
            class="category-card"
            :class="cardClasses('output')"
            :style="cardDepth('output')"
            :aria-hidden="activeCategory !== 'output' ? 'true' : undefined"
            :inert="activeCategory !== 'output' || isTurning">
            <span class="sheet-tab" :class="sheetTab('output')" aria-hidden="true">
              {{ t('cat.output') }}
            </span>
            <div class="card-head">
              <CardCrumb :label="t('cat.output')" />
              <CardSearch v-model="search" />
            </div>
            <div class="settings-scroll">
              <section class="settings-section">
                <h2 class="section-title">{{ t('group.resolution-fps') }}</h2>
                <div class="setting-line">
                  <span class="line-label">{{ t('resolution') }}</span>
                  <MdSelect v-model="resolutionSelection" variant="outlined" :items="resolutionItems" :label="t('resolution')" />
                  <span class="line-desc">{{ t('resolution-desc') }}</span>
                </div>
                <ConfigReveal :show="customResolution" :reduced-motion="reducedMotion">
                  <div class="setting-line">
                    <span class="line-label">{{ t('resolution-custom-label') }}</span>
                    <MdTextField v-model="resolution" variant="outlined" :label="t('resolution-custom-label')" :helper="t('resolution-custom-hint')" placeholder="3440x1440" required />
                  </div>
                </ConfigReveal>
                <div class="setting-line">
                  <span class="line-label">{{ t('fps') }}</span>
                  <MdTextField v-model="fps" variant="outlined" type="number" min="1" :max="0xffffffff" step="1" :label="t('fps')" class="line-num" required />
                  <span class="line-desc">{{ t('fps-desc') }}</span>
                </div>
              </section>

              <section class="settings-section">
                <h2 class="section-title">{{ t('group.encoder') }}</h2>
                <div class="setting-line">
                  <span class="line-label">{{ t('video-codec') }}</span>
                  <MdSelect v-model="videoCodec" variant="outlined" :items="VIDEO_CODECS" :label="t('video-codec')" />
                </div>
                <ConfigReveal :show="h264OversizeHint" :reduced-motion="reducedMotion">
                  <p class="line-desc">{{ t('h264-extent-hint') }}</p>
                </ConfigReveal>
                <div class="setting-line is-child">
                  <span class="line-label">{{ t('encoder-select') }}</span>
                  <MdSelect v-model="encoderSelection" variant="outlined" :items="ENCODERS" :label="t('encoder-select')" :disabled="!hwAccel" />
                  <span class="line-desc">{{ t('encoder-select-desc') }}</span>
                </div>
                <ConfigReveal :show="!hwAccel" :reduced-motion="reducedMotion">
                  <p class="line-desc">{{ t('encoder-hw-off') }}</p>
                </ConfigReveal>
                <ConfigReveal :show="encoder === 'dx12' && hwAccel" :reduced-motion="reducedMotion">
                  <p class="line-desc">{{ t('encoder-dx12-hint') }}</p>
                </ConfigReveal>
                <div class="setting-line is-child">
                  <span class="line-label">{{ t('ffmpeg-preset') }}</span>
                  <MdSelect v-model="ffmpegPreset" variant="outlined" :items="FFMPEG_PRESETS" :label="t('ffmpeg-preset')" />
                  <span class="line-desc">{{ t('ffmpeg-preset-desc') }}</span>
                </div>
                <div class="setting-line">
                  <span class="line-label">{{ t('video-format') }}</span>
                  <MdSelect v-model="videoFormat" variant="outlined" :items="VIDEO_FORMAT" :label="t('video-format')" />
                  <span class="line-desc">{{ t('video-format-desc') }}</span>
                </div>
              </section>

              <section class="settings-section">
                <h2 class="section-title">{{ t('group.bitrate') }}</h2>
                <div class="setting-line">
                  <span class="line-label">{{ t('bitrate-control') }}</span>
                  <MdSelect :model-value="bitrateControl" variant="outlined" :items="bitrateControls" :label="t('bitrate-control')" @update:model-value="setBitrateControl" />
                  <span class="line-desc">{{ t('bitrate-control-desc') }}</span>
                </div>
                <div class="setting-line is-child">
                  <span class="line-label">{{ bitrateLabel }}</span>
                  <MdTextField
                    v-model="bitrateInput"
                    variant="outlined"
                    type="number"
                    :inputmode="bitrateControl === 'CBR' ? 'decimal' : 'numeric'"
                    :label="bitrateLabel"
                    :min="bitrateControl === 'CBR' ? 0.001 : qualityMin"
                    :max="bitrateControl === 'CBR' ? undefined : qualityMax"
                    :step="bitrateControl === 'CBR' ? 'any' : 1"
                    required />
                  <span class="line-desc">{{ t('bitrate-desc') }}</span>
                </div>
              </section>

              <section class="settings-section">
                <h2 class="section-title">{{ t('group.performance') }}</h2>
                <div class="setting-line">
                  <span class="line-label">{{ t('sample-count') }}</span>
                  <MdSelect v-model="sampleCount" variant="outlined" :items="msaaItems" :label="t('sample-count')" />
                  <TipSwitch v-model="hwAccel" :label="t('hw-accel')" :tooltip="t('hw-accel-tips')" />
                </div>
                <div class="switch-grid">
                  <TipSwitch v-model="multiGpu" :label="t('multi-gpu')" :tooltip="t('multi-gpu-tips')" :disabled="!multiGpuEligible" />
                  <TipSwitch v-model="fxaa" :label="t('fxaa')" :desc="t('fxaa-tips')" />
                  <TipSwitch v-model="ffmpegThread" :label="t('ffmpeg-thread')" :desc="t('ffmpeg-thread-desc')" />
                </div>
              </section>
            </div>
          </section>
          <!-- ==================== RECORDING ==================== -->
          <section
            class="category-card"
            :class="cardClasses('recording')"
            :style="cardDepth('recording')"
            :aria-hidden="activeCategory !== 'recording' ? 'true' : undefined"
            :inert="activeCategory !== 'recording' || isTurning">
            <span class="sheet-tab" :class="sheetTab('recording')" aria-hidden="true">
              {{ t('cat.recording') }}
            </span>
            <div class="card-head">
              <CardCrumb :label="t('cat.recording')" />
              <CardSearch v-model="search" />
            </div>
            <div class="settings-scroll">
              <section class="settings-section">
                <h2 class="section-title">{{ t('group.volume') }}</h2>
                <div class="setting-line is-slider">
                  <div class="slider-head">
                    <span class="slider-name">{{ t('volume-music') }}</span>
                    <span class="line-value">{{ pctLabel(volumeMusic) }}</span>
                </div>
                  <MdSlider v-model="volumeMusic" class="line-slider" :min="0" :max="2" :step="0.01" :labelFormatter="pctLabel" :label="t('volume-music')" />
                </div>
                <div class="setting-line is-slider">
                  <div class="slider-head">
                    <span class="slider-name">{{ t('volume-sfx') }}</span>
                    <span class="line-value">{{ pctLabel(volumeSfx) }}</span>
                </div>
                  <MdSlider v-model="volumeSfx" class="line-slider" :min="0" :max="2" :step="0.01" :labelFormatter="pctLabel" :label="t('volume-sfx')" />
                </div>
              </section>

              <section class="settings-section">
                <h2 class="section-title">{{ t('group.audio-format') }}</h2>
                <div class="setting-line">
                  <span class="line-label">{{ t('audio-format') }}</span>
                  <MdSelect v-model="audioFormat" variant="outlined" :items="AUDIO_FORMATS" :label="t('audio-format')" />
                  <span class="line-desc">{{ t('audio-format-desc') }}</span>
                </div>
                <div class="setting-line is-child">
                  <span class="line-label">{{ t('audio-bit-depth') }}</span>
                  <MdSelect v-model="audioBit" variant="outlined" :items="AUDIO_BITS" :label="t('audio-bit-depth')" :disabled="audioFormat !== 'wav'" />
                  <span class="line-desc">{{ t('audio-bit-depth-desc') }}</span>
                </div>
                <div class="setting-line is-child">
                  <span class="line-label">{{ t('target_audio') }}</span>
                  <MdSelect v-model="targetAudio" variant="outlined" :items="sampleRateItems" :label="t('target_audio')" />
                  <span class="line-desc">{{ t('target_audio-desc') }}</span>
                </div>
                <div class="setting-line">
                  <span class="line-label">{{ t('buffer_size') }}</span>
                  <MdTextField :model-value="String(bufferSize)" @update:model-value="bufferSize = Number($event)" variant="outlined" inputmode="numeric" :label="t('buffer_size')" class="line-num" />
                </div>
              </section>
            </div>
          </section>
          <!-- ==================== GAME ==================== -->
          <section
            class="category-card"
            :class="cardClasses('game')"
            :style="cardDepth('game')"
            :aria-hidden="activeCategory !== 'game' ? 'true' : undefined"
            :inert="activeCategory !== 'game' || isTurning">
            <span class="sheet-tab" :class="sheetTab('game')" aria-hidden="true">
              {{ t('cat.game') }}
            </span>
            <div class="card-head">
              <CardCrumb :label="t('cat.game')" />
              <CardSearch v-model="search" />
            </div>
            <div class="settings-scroll">
              <section class="settings-section">
                <h2 class="section-title">{{ t('group.chart-scale') }}</h2>
                <div class="setting-line is-slider">
                  <div class="slider-head">
                    <span class="slider-name">{{ t('chart_ratio') }}</span>
                    <span class="line-value">{{ numLabel(chartRatio) }}</span>
                </div>
                  <MdSlider v-model="chartRatio" class="line-slider" :min="0.05" :max="1" :step="0.01" :labelFormatter="numLabel" :label="t('chart_ratio')" />
                </div>
                <div class="setting-line is-slider">
                  <div class="slider-head">
                    <span class="slider-name">{{ t('note-speed-factor') }}</span>
                    <span class="line-value">{{ numLabel(noteSpeedFactor) }}</span>
                </div>
                  <MdSlider v-model="noteSpeedFactor" class="line-slider" :min="0.1" :max="2" :step="0.01" :labelFormatter="numLabel" :label="t('note-speed-factor')" />
                </div>
                <div class="switch-grid">
                  <TipSwitch v-model="background" :label="t('background')" :desc="t('background-desc')" />
                  <TipSwitch v-model="bar" :label="t('bar')" :desc="t('bar-desc')" />
                  <TipSwitch v-model="scoreAim" :label="t('score-anim')" :desc="t('score-anim-desc')" />
                </div>
              </section>

              <section class="settings-section">
                <h2 class="section-title">{{ t('group.text-ending') }}</h2>
                <div class="setting-line">
                  <span class="line-label">{{ t('combo') }}</span>
                  <MdTextField v-model="combo" variant="outlined" :label="t('combo')" />
                </div>
                <div class="setting-line">
                  <span class="line-label">{{ t('watermark') }}</span>
                  <MdTextField v-model="watermark" variant="outlined" :label="t('watermark')" />
                </div>
                <div class="setting-line">
                  <span class="line-label">{{ t('ending-length') }}</span>
                  <MdTextField v-model="endingLength" variant="outlined" inputmode="decimal" :label="t('ending-length')" class="line-num" />
                </div>
              </section>
            </div>
          </section>
          <!-- ==================== GRAPHICS ==================== -->
          <section
            class="category-card"
            :class="cardClasses('graphics')"
            :style="cardDepth('graphics')"
            :aria-hidden="activeCategory !== 'graphics' ? 'true' : undefined"
            :inert="activeCategory !== 'graphics' || isTurning">
            <span class="sheet-tab" :class="sheetTab('graphics')" aria-hidden="true">
              {{ t('cat.graphics') }}
            </span>
            <div class="card-head">
              <CardCrumb :label="t('cat.graphics')" />
              <CardSearch v-model="search" />
            </div>
            <div class="settings-scroll">
              <section class="settings-section">
                <h2 class="section-title">{{ t('group.respack') }}</h2>
                <div class="setting-line">
                  <span class="line-label">{{ t('respack') }}</span>
                  <MdSelect
                    variant="outlined"
                    :model-value="respack.index"
                    :items="respacks"
                    item-title="name"
                    item-value="index"
                    :label="t('respack')"
                    @update:model-value="onRespackChange" />
                  <span class="line-desc">{{ t('respack-desc') }}</span>
                  <mdui-tooltip :content="t('refresh')">
                    <mdui-button-icon @click="updateRespacks">
                      <mdui-icon-refresh aria-hidden="true"></mdui-icon-refresh>
                      <span class="md-sr-only">{{ t('refresh') }}</span>
                    </mdui-button-icon>
                  </mdui-tooltip>
                  <mdui-tooltip :content="t('open-folder')">
                    <mdui-button-icon @click="openRespackFolder">
                      <mdui-icon-folder-open aria-hidden="true"></mdui-icon-folder-open>
                      <span class="md-sr-only">{{ t('open-folder') }}</span>
                    </mdui-button-icon>
                  </mdui-tooltip>
                </div>
              </section>

              <section class="settings-section">
                <h2 class="section-title">{{ t('group.note-scale') }}</h2>
                <div class="setting-line is-slider">
                  <div class="slider-head">
                    <span class="slider-name">{{ t('note-scale') }}</span>
                    <span class="line-value">{{ numLabel(noteScale) }}</span>
                </div>
                  <MdSlider v-model="noteScale" class="line-slider" :min="0" :max="5" :step="0.05" :labelFormatter="numLabel" :label="t('note-scale')" />
                </div>
              </section>

              <section class="settings-section">
                <h2 class="section-title">{{ t('group.effects') }}</h2>
                <div class="switch-grid">
                  <TipSwitch v-model="doubleHint" :label="t('double-hint')" :desc="t('double-hint-desc')" />
                  <TipSwitch v-model="aggressive" :label="t('aggressive')" :desc="t('aggressive-tips')" />
                  <TipSwitch v-model="disableParticle" :label="t('disable-particle')" :desc="t('disable-particle-desc')" />
                  <TipSwitch v-model="disableEffect" :label="t('disable-effect')" :desc="t('disable-effect-desc')" />
                </div>
              </section>

              <section class="settings-section">
                <h2 class="section-title">{{ t('group.ui') }}</h2>
                <div class="chip-row">
                  <mdui-chip
                    v-for="item in renderList"
                    :key="item"
                    variant="filter"
                    selectable
                    :selected="render.includes(item)"
                    @change="onRenderChipChange(item, $event)">
                    {{ item }}
                  </mdui-chip>
                <p class="line-desc">{{ t('render-list-desc') }}</p>
                </div>
              </section>
            </div>
          </section>
          <!-- ==================== PLAYER ==================== -->
          <section
            class="category-card"
            :class="cardClasses('player')"
            :style="cardDepth('player')"
            :aria-hidden="activeCategory !== 'player' ? 'true' : undefined"
            :inert="activeCategory !== 'player' || isTurning">
            <span class="sheet-tab" :class="sheetTab('player')" aria-hidden="true">
              {{ t('cat.player') }}
            </span>
            <div class="card-head">
              <CardCrumb :label="t('cat.player')" />
              <CardSearch v-model="search" />
            </div>
            <div class="settings-scroll">
              <section class="settings-section">
                <h2 class="section-title">{{ t('group.profile') }}</h2>
                <div class="setting-line">
                  <div class="avatar">
                    <img v-if="avatarUrl" :src="avatarUrl" alt="" class="avatar-img" />
                    <mdui-icon-person v-else class="avatar-fallback"></mdui-icon-person>
                </div>
                  <mdui-button variant="outlined" @click="chooseAvatar">
                    <mdui-icon-image--outlined slot="icon"></mdui-icon-image--outlined>
                    {{ t('player-avatar') }}
                  </mdui-button>
                  <span class="line-desc">{{ t('player-avatar-desc') }}</span>
                </div>
                <div class="setting-line">
                  <span class="line-label">{{ t('player-name') }}</span>
                  <MdTextField v-model="playerName" variant="outlined" :label="t('player-name')" />
                </div>
                <div class="setting-line">
                  <span class="line-label">{{ t('player-rks') }}</span>
                  <MdTextField v-model="playerRks" variant="outlined" inputmode="decimal" :label="t('player-rks')" class="line-num" />
                </div>
              </section>

              <section class="settings-section">
                <h2 class="section-title">{{ t('group.challenge') }}</h2>
                <div class="setting-line">
                  <span class="line-label">{{ t('challenge-rank') }}</span>
                  <MdTextField v-model="challengeRank" variant="outlined" inputmode="numeric" :label="t('challenge-rank')" class="line-num" />
                  <span class="line-desc">{{ t('challenge-rank-desc') }}</span>
                </div>
                <div class="setting-line is-child">
                  <span class="line-label">{{ t('challenge-color') }}</span>
                  <MdSelect v-model="challengeColor" variant="outlined" :items="challengeColors" :label="t('challenge-color')" />
                </div>
              </section>
            </div>
          </section>
          <!-- ==================== DEBUG ==================== -->
          <section
            class="category-card"
            :class="cardClasses('debug')"
            :style="cardDepth('debug')"
            :aria-hidden="activeCategory !== 'debug' ? 'true' : undefined"
            :inert="activeCategory !== 'debug' || isTurning">
            <span class="sheet-tab" :class="sheetTab('debug')" aria-hidden="true">
              {{ t('cat.debug') }}
            </span>
            <div class="card-head">
              <CardCrumb :label="t('cat.debug')" />
              <CardSearch v-model="search" />
            </div>
            <div class="settings-scroll">
              <section class="settings-section">
                <h2 class="section-title">{{ t('group.debug') }}</h2>
                <div class="switch-grid">
                  <TipSwitch v-model="chartDebug" :label="t('chart_debug')" :desc="t('chart_debug-desc')" />
                  <TipSwitch v-model="flidX" :label="t('flid_x')" :desc="t('flid_x-desc')" />
                  <TipSwitch v-model="handSplit" :label="t('hand-split')" :desc="t('hand-split-desc')" />
                  <TipSwitch v-model="disableLoading" :label="t('disable-loading')" :desc="t('disable-loading-tips')" />
                </div>
              </section>
            </div>
          </section>
        </div>
      </div>
    </div>
  </form>
</template>

<style scoped lang="scss">
@use '../styles/breakpoints' as bp;
@use '../styles/motion' as mo;

/* ============================================================
   ConfigView — landscape tablet MD3

   Shell: MD3 adaptive list-detail. A fixed navigation rail (the leading
   edge) owns destination switching, and the pane beside it renders exactly
   one destination. Neither column scrolls as a whole — only `.settings-scroll`
   does — so the rail and the pane header stay pinned the way a native
   Android settings app behaves on a landscape tablet.

   Spacing follows MD3's padding/gap model (md32.png): 16dp horizontal pane
   padding, 24dp between groups, 8dp between a label and its control.
   ============================================================ */

.config-root {
  display: grid;
  grid-template-columns: auto minmax(0, 1fr);
  width: 100%;
  height: 100%;
  min-height: 0;
  background-color: rgb(var(--mdui-color-surface));
}

/* ============================================================
   Navigation rail — primary destinations

   Same treatment as the app rail in `App.vue`: icon + label rows inside
   full-height pills, the list centred in the rail, one shared indicator
   travelling between rows. The row layout and, above all, an indicator that can
   leave the row it belongs to and overshoot are both outside what
   `<mdui-navigation-rail>`'s shadow parts allow — which is why this is a plain
   `<nav>` with the same construction rather than the MD3 element.
   ============================================================ */
.config-rail {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  flex-shrink: 0;
  /* Hugs the widest destination instead of a fixed 80px column: the pills would
     otherwise end short of the pane, which reads as a gap rather than chrome. */
  width: fit-content;
  min-height: 0;
  padding: 12px;
  overflow-x: hidden;
  overflow-y: auto;
  background-color: rgb(var(--mdui-color-surface));
  scrollbar-width: none;
}

.config-rail::-webkit-scrollbar {
  display: none;
}

/* A grid, not a flex column, so every pill shares one column width: labels differ
   in length per locale, and ragged pill edges would leave a different gap between
   each row and the pane. It also keeps the indicator's width constant, so only
   its position animates.

   Centred with `margin-block: auto` rather than `justify-content: center`: auto
   margins resolve to 0 once the list is taller than the rail, so an overflowing
   rail still starts at the first destination and scrolls, where `center` would
   push the top items out of reach. */
.rail-list {
  display: grid;
  gap: 4px;
  margin-block: auto;
}

/* Positioned against the rail's padding box and moved with a transform, so the
   pill is never re-laid-out while it travels — only composited. `opacity` is the
   only thing animated before `is-ready`, which keeps the very first measurement
   (from 0,0) from being animated in from the top-left corner. */
.rail-indicator {
  position: absolute;
  top: 0;
  left: 0;
  z-index: 0;
  border-radius: var(--mdui-shape-corner-full);
  background-color: rgb(var(--mdui-color-secondary-container));
  opacity: 0;
  pointer-events: none;
  will-change: transform;
  transition: opacity var(--app-motion-duration-effects-fast) linear;
}

.rail-indicator.is-ready {
  opacity: 1;
  transition:
    width var(--app-motion-duration-effects-default) var(--app-motion-spring-effects-default),
    height var(--app-motion-duration-effects-default) var(--app-motion-spring-effects-default),
    opacity var(--app-motion-duration-effects-fast) linear;
}

.rail-item {
  position: relative;
  z-index: 1;
  display: inline-flex;
  align-items: center;
  gap: 12px;
  min-height: 56px;
  padding: 0 22px 0 18px;
  border: 0;
  border-radius: var(--mdui-shape-corner-full);
  background: none;
  color: rgb(var(--mdui-color-on-surface-variant));
  font-family: inherit;
  font-size: var(--mdui-typescale-label-large-size);
  font-weight: var(--mdui-typescale-label-large-weight);
  letter-spacing: var(--mdui-typescale-label-large-tracking);
  line-height: 1;
  white-space: nowrap;
  cursor: pointer;
  -webkit-tap-highlight-color: transparent;
  transition: color 100ms var(--mdui-motion-easing-standard);
}

/* MD3 state layer as a pseudo-element, so hover and press tint the pill
   underneath instead of painting over it. */
.rail-item::before {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: inherit;
  background-color: rgb(var(--mdui-color-on-surface));
  opacity: 0;
  pointer-events: none;
  transition: opacity 100ms var(--mdui-motion-easing-standard);
}

.rail-item:hover::before {
  opacity: 0.06;
}

/* The destination the rim points at answers the pointer too — the same state layer
   a hover paints — so the lit row and the sheet named in the accent colour read as
   the same thing. */
.rail-item.is-peek-target::before {
  opacity: 0.06;
}

.rail-item:active::before {
  opacity: 0.12;
}

.rail-item.is-active {
  color: rgb(var(--mdui-color-on-secondary-container));
}

.rail-item.is-active::before {
  background-color: rgb(var(--mdui-color-on-secondary-container));
}

.rail-item:focus-visible {
  outline: 2px solid rgb(var(--mdui-color-primary));
  outline-offset: -2px;
}

/* Both icon states are stacked in one grid cell and cross-faded, so the
   outlined→filled swap is a colour change rather than a pop. */
.rail-item-icon {
  display: grid;
  place-items: center;
  flex-shrink: 0;
  width: 24px;
  height: 24px;
  font-size: 24px;
}

.rail-item-icon > * {
  grid-area: 1 / 1;
  transition: opacity 100ms var(--mdui-motion-easing-standard);
}

.rail-item-icon .icon-active {
  opacity: 0;
}

.rail-item.is-active .rail-item-icon .icon-inactive {
  opacity: 0;
}

.rail-item.is-active .rail-item-icon .icon-active {
  opacity: 1;
}

/* ============================================================
   Detail pane
   ============================================================ */
.config-pane {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
}

/* The preset row is part of each card rather than a page header above the stack:
   it names and manages the configuration the card holds, so it belongs on the
   sheet — and being on every sheet means switching destinations never makes the
   row disappear. Only the front card's copy is reachable; the rest are behind
   `inert` cards. */
.card-head {
  position: relative;
  flex-shrink: 0;
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 14px 24px 0;
}

/* A section's own rule leaves the pane within a few pixels of scroll, so during a
   hand-over the crumb lays one down here — on the fold, at the content width — and
   `CardCrumb` writes its weight as the heading climbs. Unset on cards without a crumb,
   where it stays invisible. */
.card-head::after {
  content: '';
  position: absolute;
  inset: auto 24px 0;
  height: 1px;
  background-color: rgba(var(--mdui-color-outline-variant), var(--crumb-rule, 0));
  pointer-events: none;
}

.card-title {
  margin: 0;
  font-size: var(--mdui-typescale-title-small-size);
  font-weight: 500;
  letter-spacing: 0.01em;
  color: rgb(var(--mdui-color-on-surface));
}

/* The outgoing sheet curls over the next card while the paper fan stays behind. */
.stack-area {
  position: relative;
  /* Width comes from the script (see `cardWidth`: the pane's width less the rim), so
     the sheet fills the pane and the rim lives in the pane's own trailing edge; the
     height is the pane's, so the sheet keeps filling the page vertically. */
  flex: 1;
  min-height: 0;
  margin: 16px auto 20px;
}

.card-stack {
  position: absolute;
  inset: var(--fan-gutter) var(--fan-gutter) 0 0;
}

.category-card {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  border-radius: var(--mdui-shape-corner-extra-large);
  /* `surface`, not a container tint: the group cards inside keep their own
     `container-low` fill, which a tinted sheet would flatten. The hairline is ink
     rather than a tonal outline — a fan of six sheets needs an edge you can trace,
     and grey-on-grey dissolves into the paper beside it. */
  background-color: rgb(var(--mdui-color-surface));
  border: 1px solid rgba(var(--mdui-color-on-surface), 0.38);
  box-shadow: var(--mdui-elevation-level1);
  /* A page is a surface, not a document: dragging across it must not leave a
     selection behind. Fields take one of their own. */
  user-select: none;
  /* Hover moves rear sheets. The resting front sheet keeps a transform-free
     containing block for fixed-position menus inside its fields. */
  transition: transform 150ms var(--mdui-motion-easing-emphasized-decelerate), box-shadow 120ms var(--mdui-motion-easing-standard);

}

.stack-area.is-turning .category-card {
  pointer-events: none;
}

.category-card.is-turning-sheet {
  will-change: transform, clip-path;
  transition: none;
}

.category-card.is-underlay {
  transition: none;
}

.category-card.is-emerging {
  animation: card-emerge var(--turn-duration, 340ms) cubic-bezier(0.22, 1, 0.36, 1) both;
}

.category-card.is-receding {
  animation: card-recede var(--turn-duration, 340ms) cubic-bezier(0.22, 1, 0.36, 1) both;
}

@keyframes card-emerge {
  from {
    transform: scale(0.992);
    opacity: 0.97;
  }
  to {
    transform: scale(1);
    opacity: 1;
  }
}

@keyframes card-recede {
  from {
    transform: scale(1);
    opacity: 1;
  }
  to {
    transform: scale(0.992);
    opacity: 0.97;
  }
}

@media (prefers-reduced-motion: reduce) {
  .config-root *,
  .config-root *::before,
  .config-root *::after {
    transition: none !important;
    animation: none !important;
    scroll-behavior: auto !important;
  }
}

.category-card.is-active {
  box-shadow: var(--mdui-elevation-level2);
}

/* Sheets behind the front one are scenery: not focusable, not scrollable, not
   clickable (`inert` covers both) and *blank* — only the paper edge is meant to
   show. A strip of each is always on view, and without this it would show that
   sheet's own fields, reading as a second form bleeding out of the stack. */
.category-card:not(.is-active) {
  pointer-events: none;
}

.category-card:not(.is-active):not(.is-turning-sheet):not(.is-underlay) > * {
  visibility: hidden;
}

.category-card:not(.is-active):not(.is-turning-sheet):not(.is-underlay) .settings-scroll {
  overflow: hidden;
}

/* ---------- Sheet tabs ----------
   Each sheet writes its own name on the paper the fan uncovers: bare ink, no chip,
   no fill, and only while the stack is peeked. A strip is barely `FAN_STEP` wide,
   so the name runs *along* the exposed edge — down it on the trailing rim, across
   it on the top rim, where every sheet lines up on the same diagonal. Both sit
   clear of the 28px corner radius, which would clip text tucked into the corner. */
.sheet-tab {
  position: absolute;
  right: 2px;
  bottom: 26px;
  writing-mode: vertical-rl;
  font-size: var(--mdui-typescale-label-small-size);
  line-height: 1;
  letter-spacing: 0.08em;
  color: rgb(var(--mdui-color-on-surface-variant));
  opacity: 0;
  transition: opacity 100ms var(--mdui-motion-easing-standard);
  pointer-events: none;
}

/* The sheet in hand takes part in the row like any other — including on the top
   rim, where the header's 16px padding keeps the name clear of the presets row.
   Inset on the trailing rim because there it is written inside the sheet's own
   margin, where the settings column's scrollbar runs. */
.category-card.is-active .sheet-tab {
  right: 12px;
}

.stack-area.is-peek-top .category-card .sheet-tab {
  top: 2px;
  bottom: auto;
  right: 22px;
  writing-mode: horizontal-tb;
}

/* The strip under the pointer answers in the accent colour: this is the sheet a
   click would take you to. The page in hand answers itself. */
.sheet-tab.is-peek-target {
  color: rgb(var(--mdui-color-primary));
}

/* …and behind the front sheet every child is blanked, which would take the tab
   with it. */
.category-card:not(.is-active):not(.is-turning-sheet):not(.is-underlay) > .sheet-tab {
  visibility: visible;
}

/* Written only while the fan is open, and only by the sheet that owns its strip.
   The delay is on the way in alone: an outgoing peek has to clear at once. */
.sheet-tab.is-shown {
  opacity: 1;
  transition-delay: var(--tab-delay, 0ms);
}

.settings-scroll {

  flex: 1;
  min-height: 0;
  overflow-y: auto;
  scrollbar-width: thin;
  padding: 4px 24px 24px;
  scroll-behavior: smooth;
}

/* English labels are longer than their Chinese counterparts; the column widens
   instead of letting every other row wrap to two lines. */
/* The sheet takes no selection (see `.category-card`), but a field is still a
   field: its own text stays selectable. */
.settings-scroll input,
.settings-scroll textarea {
  user-select: text;
}

.settings-section {
  padding-bottom: 8px;

  @include mo.enter-rise(10px);
  @include mo.stagger(6, 40ms, 40ms);
}

/* The rule rides on the title, not on the section: a filtered-out section is
   `display: none`, which still counts as a previous sibling, so a section's own
   border would end up drawn above whichever section happened to come first. */
.section-title {
  margin: 0 0 8px;
  padding-top: 16px;
  /* `CardCrumb` writes `--crumb-fade` on the section it is currently claiming, so the
     rule above a title goes away together with the hand-over — same weight, same
     scroll position, and it stops when the scroll stops. Unset elsewhere. */
  border-top: 1px solid rgba(var(--mdui-color-outline-variant), var(--crumb-fade, 1));
  font-size: var(--mdui-typescale-title-small-size);
  font-weight: 500;
  line-height: var(--mdui-typescale-title-small-line-height);
  letter-spacing: 0.01em;
  color: rgb(var(--mdui-color-on-surface));
}

.settings-section {
  --line-label: 124px;
}

.setting-line {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0 10px;
  min-height: 34px;
  margin-bottom: 8px;
  min-width: 0;
}

/* The label column starts where the section title does, not where the control
   does: right-aligned labels drift away from the title by however long the text
   happens to be, so nothing in the sheet shared a left edge. Left-aligned, every
   label lines up with the title above it and the controls still share the column
   the fixed width guarantees. */
.line-label {
  flex: 0 0 var(--line-label);
  min-width: 0;
  text-align: left;
  font-size: var(--mdui-typescale-body-large-size);
  line-height: 1.35;
  color: rgb(var(--mdui-color-on-surface-variant));
}

html[lang='en'] .settings-section {
  --line-label: 136px;
}

/* MD3 nests sub-items on the 8dp grid: one step (16dp) of padding, no extra
   column arithmetic — the row keeps its own label/control rhythm, it is simply
   placed one step deeper. */
.setting-line.is-child {
  padding-left: 24px;
}

.setting-line.is-slider {
  display: block;
}

.slider-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
  font-size: 15px;
  color: rgb(var(--mdui-color-on-surface-variant));
}

.setting-line > :is(mdui-select, mdui-text-field) {
  flex: 0 1 200px;
  min-width: 0;
}

.setting-line > .line-num {
  flex: 0 0 80px;
}

.setting-line :deep(mdui-text-field)::part(label),
.setting-line :deep(mdui-select)::part(text-field__label) {
  display: none;
}

.setting-line :deep(mdui-text-field)::part(container),
.setting-line :deep(mdui-select)::part(text-field__container) {
  border-radius: var(--mdui-shape-corner-small);
}

.setting-line :deep(mdui-text-field)::part(input),
.setting-line :deep(mdui-select)::part(text-field__input) {
  padding-block: 5px;
  font-size: var(--mdui-typescale-body-large-size);
}

.line-desc {
  flex: 0 0 calc(100% - var(--line-label) - 10px);
  margin: 1px 0 0 calc(var(--line-label) + 10px);
  font-size: 11px;
  line-height: 1.5;
  color: rgb(var(--mdui-color-on-surface-variant));
  opacity: 0.7;
}

.switch-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px 24px;
  padding: 6px 0 2px;
}

.line-slider {
  display: block;
  width: 100%;
}

.line-value {
  flex: 0 0 auto;
  min-width: 3.5rem;
  text-align: right;
  font-family: 'Roboto Mono', 'Consolas', monospace;
  font-size: var(--mdui-typescale-body-medium-size);
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  color: rgb(var(--mdui-color-primary));
}

.chip-row {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  padding: 6px 0 2px;
}

.is-hidden {
  display: none;
}

.preset-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 12px 0 4px;
  border-top: 1px solid rgb(var(--mdui-color-outline-variant));
}

.preset-row {
  position: relative;
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 40px;
  padding: 0 4px 0 34px;
  border-radius: var(--mdui-shape-corner-small);
  font-size: 15px;
  color: rgb(var(--mdui-color-on-surface));
  cursor: pointer;
  transition: background-color 100ms var(--mdui-motion-easing-standard);
}

.preset-row:hover {
  background-color: rgba(var(--mdui-color-on-surface), 0.06);
}

.preset-row.is-active {
  color: rgb(var(--mdui-color-primary));
}

.preset-row:focus-visible {
  outline: 2px solid rgb(var(--mdui-color-primary));
  outline-offset: -2px;
}

.preset-check {
  position: absolute;
  left: 8px;
  font-size: 18px;
  opacity: 0;
  color: rgb(var(--mdui-color-primary));
}

.preset-row.is-active .preset-check {
  opacity: 1;
}

.preset-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.preset-actions {
  display: flex;
  gap: 8px;
  padding-bottom: 12px;
}

.avatar {
  width: 44px;
  height: 44px;
  flex-shrink: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  border-radius: var(--mdui-shape-corner-full);
  overflow: hidden;
  background-color: rgb(var(--mdui-color-surface-variant));
  color: rgb(var(--mdui-color-on-surface-variant));
}

.avatar-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.avatar-fallback {
  font-size: 1.5rem;
}

/* ============================================================
   Breakpoints — MD3 window size classes

   `large` (>=1080px) shows the rail with a measured, centred grid; `medium`
   (600–1079px) narrows the rail and lets the grid fill the pane; `compact`
   (<600px) moves the rail to a horizontal scroller above the pane, because a
   fixed side rail would eat most of a phone-width window.

   The previous `max-width: 839px` block was labelled "compact" but 839px is
   actually the top of `medium`, so 600–839px windows incorrectly got the
   horizontal rail. The named mixins make that class of mistake impossible.
   ============================================================ */

@include bp.below-large {
  .settings-scroll {

    padding: 4px 20px 24px;
  }
  .card-head {
    padding: 12px 20px 0;
  }
}

@include bp.compact {
  /* The rail keeps its pills but gives up height and padding: at phone width the
     pane needs the room more than the labels do, and a full 56px row would push
     the last destination out of the rail. */
  .config-rail {
    padding: 8px;
  }
  .rail-item {
    min-height: 44px;
    padding: 0 16px 0 12px;
    gap: 8px;
    font-size: var(--mdui-typescale-label-medium-size);
  }
  .rail-item-icon {
    width: 20px;
    height: 20px;
    font-size: 20px;
  }
  .card-head {
    /* The row wraps at phone width, so the select takes the full measure and the
       three actions fall onto their own line. */
    padding: 8px 16px 0;
  }
  .settings-scroll {
    padding: 4px 16px 20px;
  }
  .setting-line {
    padding-block: 4px;
  }
  .setting-line > :is(mdui-select, mdui-text-field) {
    flex: 1 1 140px;
  }
  .switch-grid {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
