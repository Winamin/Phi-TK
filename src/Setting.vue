<i18n>

en:
  settings:
    title: Settings
    general: General
    copied: Path copied
    outputPath:
      label: "Output folder"
      none: "Default folder"
    selectFolder: "Select folder"
    copy: "Copy path"
    clear: "Reset to default folder"
    saved: "Saved"
    warning:
      select_error: "Failed to select folder: {msg}"
      copy_error: "Copy failed: please copy manually"
      derive_failed: "Could not derive colours from this image"
    background:
      label: "Background image"
      none: "No image selected"
      selectFile: "Select image"
      clear: "Clear background"
      saved: "Background saved!"
      cleared: "Background cleared"
    appearance:
      label: "Appearance"
      mode: "Theme"
      light: "Light"
      dark: "Dark"
      auto: "System"
      wallpaperColor: "Colours from wallpaper"
      wallpaperColorTip: "Match interface colours to your image. Turn off to restore blue."
      needsImage: "Select a background image to use its colours."
      wallpaperColorDone: "Accent colour derived from the wallpaper: {color}"
    language:
      item: "Interface language"
      hint: "Applies right away and is kept for the next launch"
    graphics:
      msaa: "Up to {max}× MSAA"
      unknown: "GPU capability unavailable"
    multiGpu:
      label: "Multi-GPU"
      experimental: "Experimental"
      enable: "Enable multi-GPU rendering"
      enableHint: "Also enable it for each preset under Render options → Output → Performance & quality. Turn off here to force single-GPU rendering."
      status:
        loading: "Loading multi-GPU settings…"
        detecting: "Detecting GPUs…"
        unavailable: "GPU information unavailable"
        unavailableHint: "Vulkan could not be queried. Use Re-scan GPUs to try again after updating drivers or connecting a GPU."
        noAdapters: "No Vulkan GPUs detected"
        noAdaptersHint: "Multi-GPU needs at least 2 GPUs that report H.264 or HEVC encode support for the same codec. Use Re-scan GPUs after connecting a GPU or updating drivers."
        detected: "Detected GPUs: {count}"
        codecReady: "{codec}: {count} ready"
        codecNeedsTwo: "{codec}: {count} ready (needs 2)"
        savedKeptDevices: "Saved exclusions kept: {names}"
        savedKeptPrimary: "Saved primary GPU kept: {name}"
        disabledNotice: "Multi-GPU is turned off — every render uses a single GPU. The choices below take effect when you turn it back on (the keyframe interval still applies to single-GPU renders using the built-in Vulkan encoder)."
        needsTwo: "Multi-GPU needs at least 2 GPUs that report encode support for the codec being rendered; otherwise it falls back to a single GPU."
        primaryHidden: "The Primary GPU choice is hidden while fewer than 2 GPUs are selected."
        stalePrimary: "The saved primary GPU ({name}) is not available here; Auto is used."
        requirements: "Encoder requirements and limits"
        caveat: "H.264 is capped at 4096×4096; larger output switches to HEVC automatically. Requires hardware acceleration with the Auto or Vulkan encoder in the render config. Changes apply to renders queued after saving."
      devices: "GPUs to use"
      devicesHint: "Uncheck a GPU to exclude it from multi-GPU rendering."
      discrete: "Discrete"
      integrated: "Integrated"
      virtual: "Virtual"
      cpu: "CPU"
      other: "Other"
      deviceNoEncode: "Doesn't report H.264/HEVC encode support"
      deviceExcludedIntegrated: "Integrated GPU excluded — turn on “Include integrated GPUs” in Advanced tuning"
      deviceCapped: "Not used — beyond the “Maximum GPUs” limit"
      primaryTag: "Primary"
      primaryTagH264: "Primary · H.264"
      primaryTagHEVC: "Primary · HEVC"
      primaryTagAuto: "Primary (auto)"
      primaryTagAutoH264: "Primary (auto) · H.264"
      primaryTagAutoHEVC: "Primary (auto) · HEVC"
      primary: "Primary GPU"
      primaryHint: "Renders the opening calibration sample first; the other GPUs are auxiliary. Auto prefers a discrete GPU. If the primary fails, the render restarts on a single GPU."
      primaryAuto: "Auto (prefers discrete GPU)"
      primaryAutoResolved: "Auto picks {device}."
      primaryAutoResolvedSplit: "Auto picks {a} for {codecA} and {b} for {codecB}."
      primaryOption: "{name} #{index}"
      primaryOptionIntegrated: "{name} #{index} (Integrated)"
      primaryIntegratedWarn: "Integrated GPUs are usually slower as the primary GPU."
      primaryUnavailable: "The saved primary GPU isn't available; Auto will be used."
      refresh: "Re-scan GPUs"
      refreshing: "Re-scanning…"
      useAll: "Clear exclusions"
      reset: "Reset to defaults"
      resetDone: "Multi-GPU settings reset to defaults"
      stale:
        records: "Saved GPU records that don't match the detected GPUs are ignored ({count})."
        clear: "Clear unmatched"
      advanced:
        label: "Advanced tuning"
        hint: "Scheduling, timeouts and diagnostics. Defaults suit almost everyone."
        changed: "Changed from defaults: {count}"
        includeIntegrated: "Include integrated GPUs"
        includeIntegratedHint: "Integrated GPUs can join as auxiliary GPUs when they report encode support, or be chosen as primary. They are often slower and share system memory."
        maxDevices: "Maximum GPUs"
        maxDevicesHint: "Each GPU runs its own worker process and holds its own buffers. Leave on Auto to use every selected GPU; the primary GPU is always kept."
        maxDevicesAuto: "Auto"
        maxDevicesEffectiveAll: "Up to {count} selected GPUs can run"
        maxDevicesEffectiveCapped: "Up to {used} of {enabled} selected GPUs can run"
        sample: "Calibration sample (s)"
        sampleHint: "Video seconds the primary GPU renders alone first to measure its speed. Longer gives a steadier split; shorter lets the primary join parallel work sooner."
        sampleMinOutput: "Minimum output: {seconds} s (the larger of 4 s and 2 × sample). Shorter output uses a single GPU."
        primaryChunk: "Primary block target (s)"
        primaryChunkHint: "Target render work time of one block on the primary GPU — not video length. Smaller blocks rebalance the tail more finely; larger blocks add fewer segment files and keyframes."
        auxChunk: "Auxiliary block target (s)"
        auxChunkHint: "Same target for every auxiliary GPU. Larger blocks give coarser rebalancing and re-render more work if a GPU fails; smaller blocks add more segment files and keyframes."
        keyframe: "Keyframe interval (s)"
        keyframeHint: "Applies to multi-GPU renders and single-GPU renders that use the built-in Vulkan encoder; FFmpeg encoders keep their own GOP default. Shorter means more precise seeking and larger files. In multi-GPU mode every GPU block starts with a keyframe, so spacing is also limited by each block's video length (block targets are wall-clock render time)."
        keyframeEffective: "Each GPU block starts with a keyframe; spacing is also limited by block length (targets: primary {primary} s / auxiliary {aux} s of render work)."
        preflight: "Preflight timeout (s)"
        preflightHint: "How long to wait for every GPU worker to start and initialize (auxiliary GPUs also run an encode check) before the task falls back to a single GPU. Raise it only if slow GPUs time out."
        profile: "Worker profiling"
        profileHint: "Writes per-stage timing lines (update, render, YUV, copy, wait) from each GPU worker to its worker log. Useful when diagnosing slow or failing workers; normally off. The PHITK_WORKER_PROFILE environment variable still forces it on."
      warning:
        loadFailed: "Could not load multi-GPU settings, showing defaults: {msg}"
        saveFailed: "Could not save multi-GPU settings: {msg}"
        refreshFailed: "Could not re-scan GPUs."
zh-CN:
  settings:
    title: 设置
    general: 常规
    copied: 路径已复制
    outputPath:
      label: "输出路径"
      none: "默认目录"
    selectFolder: "选择文件夹"
    copy: "复制路径"
    clear: "恢复默认目录"
    saved: "保存成功！"
    warning:
      select_error: "选择文件夹时出错：{msg}"
      copy_error: "复制失败：请手动复制"
      derive_failed: "无法从这张图片取色（格式或读取失败）"
    background:
      label: "背景图"
      none: "未选择图片"
      selectFile: "选择图片"
      clear: "清除背景"
      saved: "背景已保存！"
      cleared: "背景已清除"
    appearance:
      label: "外观"
      mode: "主题"
      light: "亮色"
      dark: "深色"
      auto: "跟随系统"
      wallpaperColor: "跟随壁纸取色"
      wallpaperColorTip: "用背景图的主色搭配界面，关闭后恢复默认蓝色。"
      needsImage: "先选择背景图，再从图片中提取主题色。"
      wallpaperColorDone: "已从壁纸取色：{color}"
    language:
      item: "界面语言"
      hint: "立即生效，下次启动时保持"
    graphics:
      msaa: "最高支持 {max}× MSAA"
      unknown: "无法读取显卡信息"
    multiGpu:
      label: "多卡渲染"
      experimental: "实验性"
      enable: "启用多卡渲染"
      enableHint: "还需在各预设的「渲染参数 → 输出 → 性能与画质」中开启。此处关闭后，所有任务都使用单卡。"
      status:
        loading: "正在读取多卡渲染设置…"
        detecting: "正在检测显卡…"
        unavailable: "无法读取显卡信息"
        unavailableHint: "Vulkan 查询失败。更新驱动或接入显卡后，请使用“重新检测显卡”重试"
        noAdapters: "未检测到 Vulkan 显卡"
        noAdaptersHint: "多卡渲染至少需要 2 张报告支持同一编码（H.264 或 HEVC）的显卡。接入显卡或更新驱动后请使用“重新检测显卡”"
        detected: "检测到显卡 {count} 张"
        codecReady: "{codec}：{count} 张就绪"
        codecNeedsTwo: "{codec}：{count} 张就绪（需要 2 张）"
        savedKeptDevices: "已保留的排除项：{names}"
        savedKeptPrimary: "已保留的主卡：{name}"
        disabledNotice: "已关闭多卡渲染——所有渲染都使用单卡。下方选择会在重新开启后生效（关键帧间隔仍会作用于使用内置 Vulkan 编码器的单卡渲染）"
        needsTwo: "多卡渲染至少需要 2 张报告支持所用编码的显卡，否则会自动回退到单卡"
        primaryHidden: "所选显卡少于 2 张时，主卡选项不会显示"
        stalePrimary: "已保存的主卡（{name}）当前不可用，将使用自动选择"
        requirements: "编码器要求与限制"
        caveat: "H.264 上限为 4096×4096，更大的输出会自动改用 HEVC。需要在渲染配置中开启硬件加速并使用自动或 Vulkan 编码器。更改对保存后加入队列的渲染生效"
      devices: "参与渲染的显卡"
      devicesHint: "取消勾选即可将显卡排除在多卡渲染之外。"
      discrete: "独显"
      integrated: "核显"
      virtual: "虚拟显卡"
      cpu: "CPU"
      other: "其他"
      deviceNoEncode: "未报告支持 H.264/HEVC 编码"
      deviceExcludedIntegrated: "核显已排除——请在“高级调校”中开启“包含核显”"
      deviceCapped: "未使用——超出“最多使用的显卡数”上限"
      primaryTag: "主卡"
      primaryTagH264: "主卡 · H.264"
      primaryTagHEVC: "主卡 · HEVC"
      primaryTagAuto: "主卡（自动）"
      primaryTagAutoH264: "主卡（自动） · H.264"
      primaryTagAutoHEVC: "主卡（自动） · HEVC"
      primary: "主卡"
      primaryHint: "先渲染开头的校准采样，其余显卡作为辅助卡。自动会优先选择独显。主卡出错时，整个渲染会在单卡上重新开始"
      primaryAuto: "自动（优先独显）"
      primaryAutoResolved: "自动选择：{device}"
      primaryAutoResolvedSplit: "{codecA} 自动选择 {a}，{codecB} 自动选择 {b}"
      primaryOption: "{name} #{index}"
      primaryOptionIntegrated: "{name} #{index}（核显）"
      primaryIntegratedWarn: "核显作为主卡通常较慢"
      primaryUnavailable: "已保存的主卡当前不可用，将使用自动选择"
      refresh: "重新检测显卡"
      refreshing: "正在重新检测…"
      useAll: "取消所有排除"
      reset: "恢复默认"
      resetDone: "多卡渲染设置已恢复默认"
      stale:
        records: "有 {count} 个已保存的显卡记录与当前检测到的显卡不匹配，将被忽略"
        clear: "清除失效记录"
      advanced:
        label: "高级调校"
        hint: "调度、超时与诊断选项。通常保持默认即可"
        changed: "已修改 {count} 项"
        includeIntegrated: "包含核显"
        includeIntegratedHint: "核显在报告支持编码时可作为辅助卡参与，也可被设为主卡，通常较慢并共享系统内存"
        maxDevices: "最多使用的显卡数"
        maxDevicesHint: "每张显卡都会启动独立的工作进程并占用自己的显存。自动表示使用所有已选显卡；主卡始终保留"
        maxDevicesAuto: "自动"
        maxDevicesEffectiveAll: "最多可运行 {count} 张已选显卡"
        maxDevicesEffectiveCapped: "最多可从 {enabled} 张已选显卡中运行 {used} 张"
        sample: "校准采样（秒）"
        sampleHint: "主卡先单独渲染的视频秒数，用于测速。越长分工越稳；越短主卡越早加入并行"
        sampleMinOutput: "最短输出时长：{seconds} 秒（取 4 秒与采样时长的 2 倍中的较大者）。更短的输出将使用单卡"
        primaryChunk: "主卡分块目标（秒）"
        primaryChunkHint: "主卡单个工作块的渲染耗时目标（而非视频时长）。块越小，尾部重平衡越细；块越大，分段与关键帧越少"
        auxChunk: "辅助卡分块目标（秒）"
        auxChunkHint: "每张辅助卡使用同样的目标。块越大，重平衡越粗、显卡失败时重做的工作越多；块越小，分段与关键帧越多"
        keyframe: "关键帧间隔（秒）"
        keyframeHint: "作用于多卡渲染以及使用内置 Vulkan 编码器的单卡渲染；FFmpeg 编码器保持自身的 GOP 默认值。越短越便于拖动定位、文件越大。多卡模式下每个分块开头都会写入关键帧，因此实际间隔还会受各分块的视频时长限制（分块目标为渲染耗时，而非视频时长）"
        keyframeEffective: "每个分块开头都会写入关键帧，实际间隔还受分块长度限制（目标工时：主卡 {primary} 秒 / 辅助卡 {aux} 秒）"
        preflight: "预检超时（秒）"
        preflightHint: "等待所有显卡工作进程启动并初始化（辅助卡还会执行编码自检）的最长时间，超时后任务回退到单卡。仅在较慢的显卡超时时调大"
        profile: "Worker 性能分析"
        profileHint: "将每张显卡工作进程的各阶段耗时（更新、渲染、YUV、拷贝、等待）写入其工作日志，在排查工作进程变慢或失败时有用，通常保持关闭。环境变量 PHITK_WORKER_PROFILE 仍会强制开启"
      warning:
        loadFailed: "无法读取多卡渲染设置，已显示默认值：{msg}"
        saveFailed: "保存多卡渲染设置失败：{msg}"
        refreshFailed: "无法重新检测显卡"
</i18n>

<script setup lang="ts">
import { ref, computed, reactive, nextTick, onBeforeUnmount, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { open } from '@tauri-apps/plugin-dialog';
import { appConfigDir } from '@tauri-apps/api/path';
import { getOutputPath, setOutputPath, clearOutputPath } from './outputPath';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';

import { changeLocale, toast } from './common';
import {
  type ThemeMode,
  applyThemeMode,
  deriveColorFromWallpaper,
  getThemeMode,
  isWallpaperColorEnabled,
  resetColorScheme,
  setWallpaperColorEnabled,
  BACKGROUND_KEY,
  SEED_COLOR,
  getDerivedColor,
} from './theme';
import { getMsaaSupport } from './msaa';
import { prefersReducedMotion } from './a11y';
import ThemePreview from './components/ThemePreview.vue';
import TipSwitch from './components/TipSwitch.vue';
import ConfigReveal from './components/ConfigReveal.vue';
import MdCheckbox from './components/md/MdCheckbox.vue';
import MdSelect from './components/md/MdSelect.vue';
import MdSlider from './components/md/MdSlider.vue';
import MdTextField from './components/md/MdTextField.vue';
import {
  DEFAULT_MULTI_GPU_SETTINGS,
  MAX_DISABLED_DEVICE_REFS,
  MULTI_GPU_UI_RANGES,
  SAVED_TOAST_COALESCE_MS,
  SLIDER_COMMIT_DEBOUNCE_MS,
  cloneMultiGpuSettings,
  codecPrimary,
  deepEqualMultiGpuSettings,
  deviceRefOf,
  effectiveAdapterOrder,
  eligibleForCodec,
  getMultiGpuSettings,
  getVulkanAdapters,
  isAdapterExcluded,
  isAdapterSelectable,
  isCappedOut,
  isDeviceDisabled,
  matchesAdapter,
  resetMultiGpuSettings,
  sanitizeMultiGpuSettings,
  saveMultiGpuSettings,
} from './multiGpuSettings';
import type { MultiGpuDeviceRef, MultiGpuSettings, VulkanAdapter, VulkanAdapters } from './model';

defineOptions({ name: 'SettingsPanel' });

const { t, locale } = useI18n();

const outputPath = ref<string>(getOutputPath());
const backgroundPath = ref<string>(localStorage.getItem(BACKGROUND_KEY) || '');

const showGraphics = ref(false);
const themeOptions: readonly ThemeMode[] = ['light', 'dark', 'auto'];
const deriving = ref(false);
const themeMode = ref<ThemeMode>(getThemeMode());
const wallpaperColor = ref(!!backgroundPath.value && isWallpaperColorEnabled());
const derivedColor = ref<string | null>(getDerivedColor());

/** Last path segment — the folders are long enough that the full one is unreadable here. */
function baseName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() || path;
}

const backgroundName = computed(() =>
  backgroundPath.value ? baseName(backgroundPath.value) : '',
);

/* The recording config probes the same command; `getMsaaSupport` caches that one probe,
   so printing the adapter here costs nothing extra on the machines that visit both. */
const gpuDevice = ref('');
const maxMsaa = ref(1);
const msaaLoading = ref(true);

function selectTheme(mode: ThemeMode) {
  themeMode.value = mode;
  applyThemeMode(mode);
}

/* `changeLocale` folds every Chinese variant onto `zh-CN`, so this component only
   ever has two states to show — and it reads the active one from i18n rather than
   from storage, so the group follows a switch made anywhere else. */
const uiLocale = computed(() => (locale.value === 'en' ? 'en' : 'zh-CN'));

function onLocaleChange(e: Event) {
  const next = (e.target as HTMLElement & { value?: string }).value;
  if (!next || next === uiLocale.value) return;
  // Writes storage, the document language, mdui's own strings and moment's; every
  // `<i18n>` block in the app follows its composer, so no reload is needed.
  changeLocale(next);
}

async function onWallpaperColorChange(enabled: boolean) {
  if (deriving.value || (enabled && !backgroundPath.value)) return;
  wallpaperColor.value = enabled;
  setWallpaperColorEnabled(enabled);
  if (!enabled) {
    resetColorScheme();
    derivedColor.value = null;
    return;
  }
  deriving.value = true;
  const hex = await deriveColorFromWallpaper(backgroundPath.value);
  deriving.value = false;
  derivedColor.value = hex;
  if (!hex) {
    wallpaperColor.value = false;
    setWallpaperColorEnabled(false);
    resetColorScheme();
    toast(t('settings.warning.derive_failed'), 'warning');
  } else {
    toast(t('settings.appearance.wallpaperColorDone', { color: hex }), 'success');
  }
}

/* Picking a folder is the save: with no field to type into there is nothing to confirm
   afterwards, so the pick lands in storage immediately and the row re-reads it. */
async function selectFolder() {
  try {
    const selected = await open({ directory: true, multiple: false, defaultPath: await appConfigDir() });
    if (selected === null) return;
    setOutputPath(Array.isArray(selected) ? selected[0] : selected);
    outputPath.value = getOutputPath();
    toast(t('settings.saved'), 'success');
  } catch (err: any) {
    toast(t('settings.warning.select_error', { msg: err.message || String(err) }), 'warning');
  }
}

async function copyPath() {
  if (!outputPath.value) return;
  try { await writeText(outputPath.value); toast(t('settings.copied'), 'success'); }
  catch { toast(t('settings.warning.copy_error'), 'warning'); }
}

function clearPath() {
  outputPath.value = '';
  clearOutputPath();
}

async function selectBackground() {
  try {
    const selected = await open({ multiple: false, filters: [{ name: 'Image', extensions: ['jpg', 'jpeg', 'png', 'webp', 'bmp'] }], defaultPath: await appConfigDir() });
    if (selected === null) return;
    const path = Array.isArray(selected) ? selected[0] : selected;
    backgroundPath.value = path as string;
    await saveBackground();
  } catch (err: any) { console.error('Failed to select background:', err); }
}

async function saveBackground() {
  if (backgroundPath.value) localStorage.setItem(BACKGROUND_KEY, backgroundPath.value);
  else localStorage.removeItem(BACKGROUND_KEY);
  window.dispatchEvent(new CustomEvent('customBackgroundChanged', { detail: backgroundPath.value }));
  if (wallpaperColor.value) await onWallpaperColorChange(true);
  else toast(t('settings.background.saved'), 'success');
}

function clearBackground() {
  backgroundPath.value = '';
  localStorage.removeItem(BACKGROUND_KEY);
  window.dispatchEvent(new CustomEvent('customBackgroundChanged', { detail: null }));
  void onWallpaperColorChange(false);
  toast(t('settings.background.cleared'), 'success');
}

/* ===== Multi-GPU settings ===== */
type SliderKey = 'sampleSeconds' | 'primaryChunkSeconds' | 'auxChunkSeconds' | 'keyframeIntervalSeconds';
type ProbeState = 'loading' | 'failed' | 'empty' | 'ready';
/* `type`, not `interface`: MdSelect's `items` prop is `Record<string, unknown>[]`-compatible. */
type SelectItem = { title: string; value: string };

const settings = ref<MultiGpuSettings>(cloneMultiGpuSettings(DEFAULT_MULTI_GPU_SETTINGS)); // optimistic working copy
const confirmed = ref<MultiGpuSettings>(cloneMultiGpuSettings(DEFAULT_MULTI_GPU_SETTINGS)); // last value returned by get/set (revert source)
const settingsReady = ref(false);
const settingsError = ref<string | null>(null);

const adapters = ref<VulkanAdapter[] | null>(null); // last good list; null until first success / after failure with none
const adaptersLoaded = ref(false);
const refreshingAdapters = ref(false);
const probeAnnouncement = ref(''); // hidden live-region text — probe lifecycle only

const advancedOpen = ref(false); // resets to collapsed on every visit (not persisted)
const reducedMotion = ref(prefersReducedMotion());

const sliderDrafts = reactive<Record<SliderKey, number>>({
  sampleSeconds: DEFAULT_MULTI_GPU_SETTINGS.schedule.sampleSeconds,
  primaryChunkSeconds: DEFAULT_MULTI_GPU_SETTINGS.schedule.primaryChunkSeconds,
  auxChunkSeconds: DEFAULT_MULTI_GPU_SETTINGS.schedule.auxChunkSeconds,
  keyframeIntervalSeconds: DEFAULT_MULTI_GPU_SETTINGS.keyframeIntervalSeconds,
});
type SliderDescriptor = {
  key: SliderKey;
  read: (s: MultiGpuSettings) => number;
  write: (s: MultiGpuSettings, v: number) => MultiGpuSettings;
};
/** Single source for the four slider rows: draft sync, patch write and reset all drive from this table. */
const SLIDER_FIELDS: readonly SliderDescriptor[] = [
  { key: 'sampleSeconds', read: (s) => s.schedule.sampleSeconds, write: (s, v) => ({ ...s, schedule: { ...s.schedule, sampleSeconds: v } }) },
  { key: 'primaryChunkSeconds', read: (s) => s.schedule.primaryChunkSeconds, write: (s, v) => ({ ...s, schedule: { ...s.schedule, primaryChunkSeconds: v } }) },
  { key: 'auxChunkSeconds', read: (s) => s.schedule.auxChunkSeconds, write: (s, v) => ({ ...s, schedule: { ...s.schedule, auxChunkSeconds: v } }) },
  { key: 'keyframeIntervalSeconds', read: (s) => s.keyframeIntervalSeconds, write: (s, v) => ({ ...s, keyframeIntervalSeconds: v }) },
];
const timeoutDraft = ref<number | string>(DEFAULT_MULTI_GPU_SETTINGS.preflightTimeoutSeconds);
const timeoutDraftDirty = ref(false); // true while the user has typed a value not yet committed

const sliderTimers: Partial<Record<SliderKey, number>> = {}; // non-reactive debounce handles
let saveSeq = 0; // component-level latest-wins guard
let lastSavedToastAt = 0; // toast coalescing
let announceTimer: number | undefined;
let disposed = false; // set on unmount: late async completions must not touch UI/toasts/timers
let resetting = false; // in-flight reset guard (the Reset button is not disabled by the template)
let initialProbeAnnounced = false;
const advancedToggleEl = ref<HTMLButtonElement | null>(null);

const motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
reducedMotion.value = motionQuery.matches;
function onMotionChange(e: MediaQueryListEvent) {
  reducedMotion.value = e.matches;
}
motionQuery.addEventListener('change', onMotionChange);

/* ----- Computed values ----- */
const sortedAdapters = computed<VulkanAdapter[]>(() => [...(adapters.value ?? [])].sort((a, b) => a.index - b.index));
const hasAdapterList = computed(() => (adapters.value?.length ?? 0) > 0);

const probeState = computed<ProbeState>(() => {
  if (!adaptersLoaded.value) return 'loading';
  if (adapters.value === null) return 'failed';
  return adapters.value.length === 0 ? 'empty' : 'ready';
});

/** True while a probe is in flight and there is no list worth keeping on screen. */
const detectingWithoutList = computed(() => !adaptersLoaded.value || (refreshingAdapters.value && !hasAdapterList.value));

/* Rust `select_devices` matches disabled refs against each codec's capable list and the pinned
   primary against the post-policy eligible list; these universes mirror that for the preview. */
const capableH264 = computed<VulkanAdapter[]>(() => sortedAdapters.value.filter((a) => a.h264Encode));
const capableHEVC = computed<VulkanAdapter[]>(() => sortedAdapters.value.filter((a) => a.hevcEncode));
const eligibleH264 = computed<VulkanAdapter[]>(() => eligibleForCodec(settings.value, sortedAdapters.value, 'h264'));
const eligibleHEVC = computed<VulkanAdapter[]>(() => eligibleForCodec(settings.value, sortedAdapters.value, 'hevc'));
const orderH264 = computed<VulkanAdapter[]>(() => effectiveAdapterOrder(settings.value, sortedAdapters.value, 'h264'));
const orderHEVC = computed<VulkanAdapter[]>(() => effectiveAdapterOrder(settings.value, sortedAdapters.value, 'hevc'));
const h264Ready = computed(() => orderH264.value.length);
const hevcReady = computed(() => orderHEVC.value.length);

/** An adapter is excluded per codec it reports (Rust never matches disabled refs across codecs). */
function isDeviceDisabledUi(a: VulkanAdapter): boolean {
  const s = settings.value;
  if (a.h264Encode && isDeviceDisabled(s, a, capableH264.value)) return true;
  if (a.hevcEncode && isDeviceDisabled(s, a, capableHEVC.value)) return true;
  return false;
}
function isParticipating(a: VulkanAdapter): boolean {
  return isAdapterSelectable(a) && !isAdapterExcluded(settings.value, a) && !isDeviceDisabledUi(a);
}
const enabledAdapters = computed<VulkanAdapter[]>(() => sortedAdapters.value.filter((a) => isParticipating(a)));

/** True when a saved ref matches `a` in the capable list of a codec `a` reports (mirrors the UI checkbox and Rust). */
function refMatchesAdapterForToggle(ref: MultiGpuDeviceRef, a: VulkanAdapter): boolean {
  return (a.h264Encode && matchesAdapter(ref, a, capableH264.value)) || (a.hevcEncode && matchesAdapter(ref, a, capableHEVC.value));
}
/** True when a saved ref matches `a` in one of `a`'s codec eligible lists (the universe Rust elects the primary in). */
function refMatchesEligible(ref: MultiGpuDeviceRef, a: VulkanAdapter): boolean {
  if (eligibleH264.value.includes(a) && matchesAdapter(ref, a, eligibleH264.value)) return true;
  return eligibleHEVC.value.includes(a) && matchesAdapter(ref, a, eligibleHEVC.value);
}
/** True when a saved ref matches `a` in any universe Rust can honor: detected, per-codec capable, or per-codec eligible. */
function refMatchesAdapterInAnyUniverse(ref: MultiGpuDeviceRef, a: VulkanAdapter): boolean {
  return (
    matchesAdapter(ref, a, sortedAdapters.value) ||
    refMatchesAdapterForToggle(ref, a) ||
    refMatchesEligible(ref, a)
  );
}
function refMatchesAnywhere(ref: MultiGpuDeviceRef): boolean {
  return sortedAdapters.value.some((a) => refMatchesAdapterInAnyUniverse(ref, a));
}

const showPrimary = computed(() => settingsReady.value && probeState.value === 'ready' && enabledAdapters.value.length >= 2);

function codecSegment(codec: 'H.264' | 'HEVC', count: number): string {
  return count >= 2
    ? t('settings.multiGpu.status.codecReady', { codec, count })
    : t('settings.multiGpu.status.codecNeedsTwo', { codec, count });
}
const codecCounts = computed(() => [
  { codec: 'H.264', count: h264Ready.value },
  { codec: 'HEVC', count: hevcReady.value },
] as const);
const summaryLine = computed(() =>
  [t('settings.multiGpu.status.detected', { count: sortedAdapters.value.length }), ...codecCounts.value.map(({ codec, count }) => codecSegment(codec, count))].join(' · '),
);
const shortSummary = computed(() => (h264Ready.value < 2 || hevcReady.value < 2 ? `${summaryLine.value}${locale.value === 'en' ? ' ' : ''}${t('settings.multiGpu.status.needsTwo')}` : summaryLine.value));

const unmatchedDisabled = computed<MultiGpuDeviceRef[]>(() => settings.value.disabledDevices.filter((r) => !refMatchesAnywhere(r)));
const unmatchedPrimary = computed<MultiGpuDeviceRef | null>(() => {
  const p = settings.value.primaryDevice;
  if (!p) return null;
  return refMatchesAnywhere(p) ? null : p;
});
const staleCount = computed(() => unmatchedDisabled.value.length + (unmatchedPrimary.value ? 1 : 0));
const showStale = computed(() => probeState.value === 'ready' && staleCount.value > 0);

const savedKeptLines = computed<string[]>(() => {
  if (probeState.value !== 'failed' && probeState.value !== 'empty') return [];
  const lines: string[] = [];
  if (unmatchedDisabled.value.length > 0) {
    lines.push(t('settings.multiGpu.status.savedKeptDevices', { names: unmatchedDisabled.value.map((r) => r.name || `#${r.index}`).join(locale.value === 'en' ? ', ' : '、') }));
  }
  if (unmatchedPrimary.value) {
    lines.push(t('settings.multiGpu.status.savedKeptPrimary', { name: unmatchedPrimary.value.name || `#${unmatchedPrimary.value.index}` }));
  }
  return lines;
});

const statusLines = computed<string[]>(() => {
  if (!settingsReady.value) return [t('settings.multiGpu.status.loading')];
  if (detectingWithoutList.value) return [t('settings.multiGpu.status.detecting')];
  const state = probeState.value;
  if (state === 'failed') return [t('settings.multiGpu.status.unavailable'), t('settings.multiGpu.status.unavailableHint'), ...savedKeptLines.value];
  if (state === 'empty') return [t('settings.multiGpu.status.noAdapters'), t('settings.multiGpu.status.noAdaptersHint'), ...savedKeptLines.value];
  const lines: string[] = [];
  if (!settings.value.enabled) lines.push(t('settings.multiGpu.status.disabledNotice'));
  if (h264Ready.value < 2 || hevcReady.value < 2) lines.push(t('settings.multiGpu.status.needsTwo'));
  if (enabledAdapters.value.length < 2) lines.push(t('settings.multiGpu.status.primaryHidden'));
  if (!showPrimary.value && unmatchedPrimary.value) {
    lines.push(t('settings.multiGpu.status.stalePrimary', { name: unmatchedPrimary.value.name || `#${unmatchedPrimary.value.index}` }));
  }
  return lines;
});

function primaryLabel(a: VulkanAdapter): string {
  return t('settings.multiGpu.primaryOption', { name: a.name, index: a.index });
}
const primaryItems = computed<SelectItem[]>(() => [
  { title: t('settings.multiGpu.primaryAuto'), value: '' },
  ...enabledAdapters.value.map((a) => ({
    title: a.integrated ? t('settings.multiGpu.primaryOptionIntegrated', { name: a.name, index: a.index }) : primaryLabel(a),
    value: String(a.index),
  })),
]);
/** Saved primary resolved against the codec eligible lists (the universes Rust elects the primary in). */
const matchedEnabledPrimary = computed<VulkanAdapter | null>(() => {
  const sel = settings.value.primaryDevice;
  if (!sel) return null;
  return enabledAdapters.value.find((a) => refMatchesEligible(sel, a)) ?? null;
});
const primaryValue = computed(() => {
  const match = matchedEnabledPrimary.value;
  return match ? String(match.index) : '';
});
/** Full name of the selected option, surfaced as the select's native tooltip when the field clips it. */
const primarySelectTitle = computed(() => primaryItems.value.find((i) => i.value === primaryValue.value)?.title ?? '');

/** Auto-resolution hint when the saved primary is Auto; null when a primary is pinned. */
const primaryAutoLine = computed<string | null>(() => {
  if (settings.value.primaryDevice !== null) return null;
  const p264 = codecPrimary(settings.value, sortedAdapters.value, 'h264');
  const phevc = codecPrimary(settings.value, sortedAdapters.value, 'hevc');
  if (!p264 && !phevc) return null;
  if (p264 && phevc && p264.index !== phevc.index) {
    return t('settings.multiGpu.primaryAutoResolvedSplit', { a: primaryLabel(p264), b: primaryLabel(phevc), codecA: 'H.264', codecB: 'HEVC' });
  }
  if (p264) return t('settings.multiGpu.primaryAutoResolved', { device: primaryLabel(p264) });
  if (phevc) return t('settings.multiGpu.primaryAutoResolved', { device: primaryLabel(phevc) });
  return null;
});

const autoPrimaries = computed<VulkanAdapter[]>(() =>
  [codecPrimary(settings.value, sortedAdapters.value, 'h264'), codecPrimary(settings.value, sortedAdapters.value, 'hevc')].filter((a): a is VulkanAdapter => a !== null),
);

/** Integrated-primary warning: explicit match when pinned, else any usable codec's auto primary. */
const primaryIntegratedWarn = computed<boolean>(() => {
  if (!showPrimary.value) return false;
  if (settings.value.primaryDevice) {
    const match = matchedEnabledPrimary.value;
    if (match) return match.integrated;
  }
  return autoPrimaries.value.some((a) => a.integrated);
});

/** Saved primary matches no *enabled* adapter (disabled, excluded, codec-incapable, unplugged). Row-level hint; row visible only when showPrimary. */
const primaryUnavailable = computed<boolean>(() => settings.value.primaryDevice !== null && matchedEnabledPrimary.value === null);

const maxDevicesItems = computed<SelectItem[]>(() => {
  const items: SelectItem[] = [{ title: t('settings.multiGpu.advanced.maxDevicesAuto'), value: '' }];
  const values: number[] = [...MULTI_GPU_UI_RANGES.maxDevicesOptions];
  // Hand-edited file may hold a sanitized value not in the presets (e.g. 16): show it rather than an empty field.
  const current = settings.value.maxDevices;
  if (current !== null && !values.includes(current)) values.push(current);
  values.sort((a, b) => a - b);
  for (const n of values) items.push({ title: String(n), value: String(n) });
  return items;
});
const maxDevicesValue = computed(() => (settings.value.maxDevices === null ? '' : String(settings.value.maxDevices)));

/**
 * Derived "will run" line: only when multi-GPU is enabled and at least one codec's order is usable,
 * counted from the per-codec orders (the backend selects per codec), not the codec-agnostic participant count.
 */
const maxDevicesDerived = computed<string | null>(() => {
  if (probeState.value !== 'ready' || !settingsReady.value) return null;
  if (!settings.value.enabled) return null; // master switch off: no multi-GPU, so never promise GPUs "will run"
  const usableOrders = [orderH264.value, orderHEVC.value].filter((o) => o.length >= 2);
  if (usableOrders.length === 0) return null;
  const used = Math.max(...usableOrders.map((o) => o.length));
  const enabled = enabledAdapters.value.length;
  return used < enabled
    ? t('settings.multiGpu.advanced.maxDevicesEffectiveCapped', { used, enabled })
    : t('settings.multiGpu.advanced.maxDevicesEffectiveAll', { count: enabled });
});

/* Derived lines use committed settings (`settings`), never the slider drafts. */
const sampleMinOutput = computed(() => t('settings.multiGpu.advanced.sampleMinOutput', { seconds: Math.max(4, 2 * settings.value.schedule.sampleSeconds).toFixed(1) }));
const keyframeEffective = computed(() =>
  t('settings.multiGpu.advanced.keyframeEffective', {
    primary: settings.value.schedule.primaryChunkSeconds.toFixed(1),
    aux: settings.value.schedule.auxChunkSeconds.toFixed(1),
  }),
);

const advancedChangedCount = computed(() => {
  const s = settings.value;
  const d = DEFAULT_MULTI_GPU_SETTINGS;
  let n = 0;
  if (s.includeIntegrated !== d.includeIntegrated) n++;
  if (s.maxDevices !== d.maxDevices) n++;
  if (s.schedule.sampleSeconds !== d.schedule.sampleSeconds) n++;
  if (s.schedule.primaryChunkSeconds !== d.schedule.primaryChunkSeconds) n++;
  if (s.schedule.auxChunkSeconds !== d.schedule.auxChunkSeconds) n++;
  if (s.keyframeIntervalSeconds !== d.keyframeIntervalSeconds) n++;
  if (s.preflightTimeoutSeconds !== d.preflightTimeoutSeconds) n++;
  if (s.workerProfile !== d.workerProfile) n++;
  return n;
});
const advancedHintText = computed(() =>
  advancedChangedCount.value > 0 ? t('settings.multiGpu.advanced.changed', { count: advancedChangedCount.value }) : t('settings.multiGpu.advanced.hint'),
);

const isDefault = computed(() => deepEqualMultiGpuSettings(settings.value, DEFAULT_MULTI_GPU_SETTINGS));
const canReset = computed(() => settingsReady.value && (!isDefault.value || !!settingsError.value));
const hasDisabledRefs = computed(() => settings.value.disabledDevices.length > 0);
const scanBusy = computed(() => !adaptersLoaded.value || refreshingAdapters.value);

const formatSeconds1 = (v: number) => `${v.toFixed(1)} s`;
const formatWholeSeconds = (v: number) => `${v} s`;

/* ----- Template helpers ----- */
function deviceTypeLabel(a: VulkanAdapter): string {
  switch (a.deviceType) {
    case 'discrete':
      return t('settings.multiGpu.discrete');
    case 'integrated':
      return t('settings.multiGpu.integrated');
    case 'virtual':
      return t('settings.multiGpu.virtual');
    case 'cpu':
      return t('settings.multiGpu.cpu');
    default:
      return t('settings.multiGpu.other');
  }
}

function unusableNote(a: VulkanAdapter): string | null {
  if (!isAdapterSelectable(a)) return t('settings.multiGpu.deviceNoEncode');
  if (isAdapterExcluded(settings.value, a)) return t('settings.multiGpu.deviceExcludedIntegrated');
  return null;
}
function isOff(a: VulkanAdapter): boolean {
  return unusableNote(a) === null && isDeviceDisabledUi(a);
}
/** Participating adapters a cap excludes from every usable codec order; computed once, read by rows/aria. */
const cappedOutIndexes = computed<Set<number>>(() => {
  const set = new Set<number>();
  if (settings.value.maxDevices === null || probeState.value !== 'ready') return set;
  for (const a of sortedAdapters.value) {
    if (isCappedOut(settings.value, sortedAdapters.value, a)) set.add(a.index);
  }
  return set;
});
function cappedNote(a: VulkanAdapter): string | null {
  return cappedOutIndexes.value.has(a.index) ? t('settings.multiGpu.deviceCapped') : null;
}
function isTwin(a: VulkanAdapter): boolean {
  return sortedAdapters.value.some((o) => o.index !== a.index && o.name === a.name);
}
function hex4(n: number): string {
  return (n >>> 0).toString(16).toUpperCase().padStart(4, '0');
}
function adapterIds(a: VulkanAdapter): string {
  return `${hex4(a.vendorId)}:${hex4(a.deviceId)}`;
}

/** Per-adapter primary tag, truthful per codec (a mixed-codec machine never gets a false global tag). */
const primaryTagByIndex = computed<Record<number, string>>(() => {
  const sel = settings.value.primaryDevice;
  const list = sortedAdapters.value;
  const orders: Array<{ codec: 'h264' | 'hevc'; order: VulkanAdapter[]; eligible: VulkanAdapter[] }> = [
    { codec: 'h264', order: orderH264.value, eligible: eligibleH264.value },
    { codec: 'hevc', order: orderHEVC.value, eligible: eligibleHEVC.value },
  ];
  const tags: Record<number, string> = {};
  for (const a of list) {
    const leads = orders.filter((o) => o.order.length >= 2 && o.order[0].index === a.index);
    if (leads.length === 0) continue;
    // Per codec the adapter leads: pinned only if the saved ref matches it in that codec's eligible list.
    let pinned = false;
    if (sel !== null) {
      pinned = leads.some((l) => l.eligible.some((x) => x.index === a.index && matchesAdapter(sel, x, l.eligible)));
    }
    const h = leads.some((l) => l.codec === 'h264');
    const v = leads.some((l) => l.codec === 'hevc');
    let text: string;
    if (pinned) {
      text = h && v ? t('settings.multiGpu.primaryTag') : h ? t('settings.multiGpu.primaryTagH264') : t('settings.multiGpu.primaryTagHEVC');
    } else {
      text = h && v ? t('settings.multiGpu.primaryTagAuto') : h ? t('settings.multiGpu.primaryTagAutoH264') : t('settings.multiGpu.primaryTagAutoHEVC');
    }
    tags[a.index] = text;
  }
  return tags;
});
function primaryTagFor(a: VulkanAdapter): string {
  return primaryTagByIndex.value[a.index] ?? '';
}

/** Composed accessible name of a device checkbox: name, #index, type, codecs|noEncode, tag?, note?. */
function adapterAria(a: VulkanAdapter): string {
  const sep = locale.value === 'en' ? ', ' : '，';
  const parts = [a.name, `#${a.index}`, deviceTypeLabel(a)];
  const codecs = [a.h264Encode ? 'H.264' : null, a.hevcEncode ? 'HEVC' : null].filter((x): x is string => x !== null).join(sep);
  parts.push(codecs || t('settings.multiGpu.deviceNoEncode'));
  const tag = primaryTagFor(a);
  if (tag) parts.push(tag);
  // When no codec is reported the codec slot already says deviceNoEncode; don't repeat it.
  if (codecs) {
    const note = unusableNote(a) ?? cappedNote(a);
    if (note) parts.push(note);
  }
  return parts.join(sep);
}

/* ----- Load, probe, save pipeline ----- */
function errMessage(err: unknown): string {
  const msg = err && typeof err === 'object' && 'message' in err ? (err as { message?: unknown }).message : undefined;
  return (typeof msg === 'string' && msg) || String(err);
}

/** Clears then re-sets the hidden live region after 30 ms so repeats re-announce (same trick as `announce`). */
function setProbeAnnouncement(text: string) {
  if (disposed) return;
  probeAnnouncement.value = '';
  window.clearTimeout(announceTimer);
  announceTimer = window.setTimeout(() => {
    probeAnnouncement.value = text;
  }, 30);
}

/** Text for the hidden live region: probe lifecycle only — never called on settings saves/toggles. */
function probeMessage(): string {
  if (detectingWithoutList.value) return t('settings.multiGpu.status.detecting');
  const state = probeState.value;
  if (state === 'failed') return t('settings.multiGpu.status.unavailable');
  if (state === 'empty') return t('settings.multiGpu.status.noAdapters');
  if (state === 'loading') return t('settings.multiGpu.status.detecting');
  return shortSummary.value;
}

/**
 * The mount-time probe may settle before `get_multi_gpu_settings`; announcing then would read
 * counts derived from defaults. Hold the settled announcement until both have arrived (once).
 */
function maybeAnnounceInitialProbe() {
  if (initialProbeAnnounced || disposed || !settingsReady.value || !adaptersLoaded.value) return;
  initialProbeAnnounced = true;
  setProbeAnnouncement(probeMessage());
}

function toastSaved() {
  const now = Date.now();
  if (now - lastSavedToastAt < SAVED_TOAST_COALESCE_MS) return;
  lastSavedToastAt = now;
  toast(t('settings.saved'), 'success');
}

/** UI range for a slider key; Rust's hard clamps can be wider than the slider, so drafts are clamped for display only. */
function sliderRange(key: SliderKey) {
  return key === 'keyframeIntervalSeconds' ? MULTI_GPU_UI_RANGES.keyframeIntervalSeconds : MULTI_GPU_UI_RANGES.schedule[key];
}
/** Copies effective settings into the drafts, leaving pending (debounced slider or dirty timeout) drafts untouched. */
function syncDrafts(copy: MultiGpuSettings) {
  for (const field of SLIDER_FIELDS) {
    if (sliderTimers[field.key] === undefined) {
      const range = sliderRange(field.key);
      // A stored value inside Rust's hard clamp but outside the slider range (e.g. sample 0.25 s)
      // would otherwise show a readout that disagrees with the native range input; clamp the display
      // draft only — `settings` keeps the loaded value until the user actually moves the slider.
      sliderDrafts[field.key] = Math.min(range.max, Math.max(range.min, field.read(copy)));
    }
  }
  if (!timeoutDraftDirty.value) timeoutDraft.value = copy.preflightTimeoutSeconds;
}

/** Copies the effective settings into state; drafts with a pending slider timer (or a dirty timeout field) are not overwritten. */
function applyEffective(eff: MultiGpuSettings) {
  const copy = cloneMultiGpuSettings(eff);
  confirmed.value = cloneMultiGpuSettings(copy);
  settings.value = copy;
  syncDrafts(copy);
}

type SettingsPatch = (current: MultiGpuSettings) => MultiGpuSettings;

/** Optimistic save-on-change: sanitize -> no-op guard -> optimistic assign -> serialized save -> reconcile / revert. */
async function commit(patch: SettingsPatch): Promise<boolean> {
  const next = sanitizeMultiGpuSettings(patch(settings.value));
  if (deepEqualMultiGpuSettings(next, settings.value)) return true; // no invoke, no toast
  const seq = ++saveSeq;
  settings.value = next; // optimistic
  try {
    const eff = await saveMultiGpuSettings(next);
    if (disposed) return true;
    // Every queued save is written, so the resolution is the last value on disk. Advance
    // `confirmed` even when a newer draft is in flight, so that draft's failure reverts to
    // what the file really holds rather than to a superseded pre-save value.
    confirmed.value = cloneMultiGpuSettings(eff);
    settingsError.value = null; // a successful write replaces a corrupt/unreadable file
    if (seq === saveSeq) {
      applyEffective(eff);
      toastSaved();
    }
    return true;
  } catch (err) {
    if (disposed) return false;
    if (seq === saveSeq) applyEffective(confirmed.value); // revert settings + drafts to the last confirmed value
    // Errors are never coalesced or suppressed; a stale failure still tells the user this change was not saved.
    toast(t('settings.multiGpu.warning.saveFailed', { msg: errMessage(err) }), 'warning');
    return false;
  }
}

/** A button that disables itself (or a row that unmounts) drops keyboard focus to <body>; hand it to the always-present Advanced toggle. */
function rescueFocusAfterAction() {
  void nextTick(() => {
    if (!document.activeElement || document.activeElement === document.body) {
      advancedToggleEl.value?.focus({ preventScroll: true });
    }
  });
}

/**
 * If DOM focus is inside a ConfigReveal region that just became inert/hidden (e.g. the Primary row
 * collapsed after unchecking adapters), it would fall to <body>; move it to the Advanced toggle.
 */
function rescueFocusFromRegion(contains: (el: Element) => boolean) {
  if (disposed) return;
  const active = document.activeElement;
  if (!(active instanceof Element) || active === document.body || !contains(active)) return;
  void nextTick(() => {
    if (disposed) return;
    const now = document.activeElement;
    if (!now || now === document.body || contains(now)) advancedToggleEl.value?.focus({ preventScroll: true });
  });
}
watch(showPrimary, (show) => {
  if (!show) rescueFocusFromRegion((el) => el.closest('.config-reveal') !== null && el.closest('#multi-gpu-advanced') === null);
});
watch(advancedOpen, (open) => {
  if (!open) rescueFocusFromRegion((el) => el.closest('#multi-gpu-advanced') !== null);
});

/* ----- Control handlers ----- */
function onEnabledChange(v: boolean) {
  if (typeof v !== 'boolean' || v === settings.value.enabled) return;
  void commit((s) => ({ ...s, enabled: v }));
}

function onWorkerProfileChange(v: boolean) {
  if (typeof v !== 'boolean' || v === settings.value.workerProfile) return;
  void commit((s) => ({ ...s, workerProfile: v }));
}

function adapterForRef(ref: MultiGpuDeviceRef | null): VulkanAdapter | null {
  if (!ref) return null;
  return sortedAdapters.value.find((a) => matchesAdapter(ref, a, sortedAdapters.value)) ?? null;
}

function onIncludeIntegratedChange(v: boolean) {
  if (typeof v !== 'boolean' || v === settings.value.includeIntegrated) return;
  void commit((s) => {
    // Turning integrated GPUs off clears an integrated primary in the same save. When
    // the probe has failed, adapterForRef is null and the saved primary is left intact.
    const clearsPrimary = !v && adapterForRef(s.primaryDevice)?.integrated === true;
    return { ...s, includeIntegrated: v, ...(clearsPrimary ? { primaryDevice: null } : {}) };
  });
}

function onAdapterToggle(a: VulkanAdapter, checked: boolean) {
  // The row is only toggleable while usable (reports a codec and is not excluded by policy);
  // a user-unchecked row is still usable, so it can be checked again.
  if (typeof checked !== 'boolean' || !settingsReady.value || unusableNote(a) !== null) return;
  if (checked) {
    // Re-enable: drop every saved ref that matches this adapter in a codec it reports
    // (exact tuple or unique vendor:device fallback within that codec's capable list, as Rust does).
    void commit((s) => ({ ...s, disabledDevices: s.disabledDevices.filter((r) => !refMatchesAdapterForToggle(r, a)) }));
  } else {
    // Exclude: append the ref and clear a matching primary in the same save.
    const ref = deviceRefOf(a);
    void commit((s) => {
      const already = s.disabledDevices.some((r) => refMatchesAdapterForToggle(r, a));
      let disabledDevices = already ? s.disabledDevices : [...s.disabledDevices, ref];
      // Rust keeps the first 32 refs. Evict the oldest exclusion instead of letting the sanitizer
      // silently drop the new one (which would make the checkbox snap back to checked).
      if (disabledDevices.length > MAX_DISABLED_DEVICE_REFS) disabledDevices = disabledDevices.slice(disabledDevices.length - MAX_DISABLED_DEVICE_REFS);
      const clearsPrimary = s.primaryDevice !== null && refMatchesAdapterForToggle(s.primaryDevice, a);
      return { ...s, disabledDevices, ...(clearsPrimary ? { primaryDevice: null } : {}) };
    });
  }
}

function onPrimaryChange(v: unknown) {
  if (typeof v !== 'string') return;
  if (!settingsReady.value || enabledAdapters.value.length < 2) return;
  if (v === primaryValue.value) return; // echo guard
  if (v === '') {
    void commit((s) => ({ ...s, primaryDevice: null }));
    return;
  }
  const match = enabledAdapters.value.find((a) => String(a.index) === v);
  if (!match) return;
  const ref = deviceRefOf(match);
  void commit((s) => ({ ...s, primaryDevice: ref }));
}

function onMaxDevicesChange(v: unknown) {
  if (typeof v !== 'string') return;
  const current = settings.value.maxDevices === null ? '' : String(settings.value.maxDevices);
  if (v === current) return; // echo guard
  if (v === '') {
    void commit((s) => ({ ...s, maxDevices: null }));
    return;
  }
  const n = Number(v);
  if (!Number.isFinite(n) || n < MULTI_GPU_UI_RANGES.maxDevicesHardMin) return;
  const clamped = Math.min(MULTI_GPU_UI_RANGES.maxDevicesHardMax, Math.max(MULTI_GPU_UI_RANGES.maxDevicesHardMin, Math.round(n)));
  void commit((s) => ({ ...s, maxDevices: clamped }));
}

/* ----- Sliders: draft live, trailing 300 ms debounce per field ----- */
function commitSlider(key: SliderKey) {
  if (sliderTimers[key] !== undefined) {
    window.clearTimeout(sliderTimers[key]);
    delete sliderTimers[key];
  }
  const field = SLIDER_FIELDS.find((f) => f.key === key);
  if (!field) return;
  const value = sliderDrafts[key];
  void commit((s) => field.write(s, value));
}

function onDraft(key: SliderKey, v: number) {
  if (!Number.isFinite(v)) return;
  sliderDrafts[key] = v; // readout moves live; nothing is persisted yet
  window.clearTimeout(sliderTimers[key]);
  sliderTimers[key] = window.setTimeout(() => commitSlider(key), SLIDER_COMMIT_DEBOUNCE_MS);
}

function flushPendingSliders() {
  for (const key of Object.keys(sliderTimers) as SliderKey[]) {
    window.clearTimeout(sliderTimers[key]);
    commitSlider(key); // no-op guard skips unchanged drafts
  }
}

/* ----- Preflight text field: commit on change / focusout, never per keystroke ----- */
function onTimeoutInput(v: string | number) {
  timeoutDraft.value = v;
  timeoutDraftDirty.value = String(v) !== String(settings.value.preflightTimeoutSeconds);
}

async function onTimeoutCommit() {
  const current = settings.value.preflightTimeoutSeconds;
  if (!timeoutDraftDirty.value) {
    // No edit since the draft was synced (change followed by focusout on the same value, or a
    // hand-edited 301–600 merely focused and blurred): keep the loaded value as-is (O3).
    timeoutDraft.value = current;
    return;
  }
  const raw = timeoutDraft.value;
  const num = typeof raw === 'string' ? (raw.trim() === '' ? NaN : Number(raw)) : Number(raw);
  if (raw === '' || !Number.isFinite(num)) {
    // Empty / non-numeric: restore the current value silently (no save, no toast).
    timeoutDraftDirty.value = false;
    timeoutDraft.value = current;
    return;
  }
  const v = Math.round(Math.min(MULTI_GPU_UI_RANGES.preflightTimeoutSeconds.max, Math.max(MULTI_GPU_UI_RANGES.preflightTimeoutSeconds.min, num)));
  timeoutDraftDirty.value = false; // lets success/revert sync the draft
  timeoutDraft.value = v; // optimistic display of the clamped value
  await commit((s) => ({ ...s, preflightTimeoutSeconds: v }));
  // commit's catch already reverted settings + timeoutDraft (dirty is false); reconcile on success/stale-echo.
  if (!disposed && !timeoutDraftDirty.value) timeoutDraft.value = settings.value.preflightTimeoutSeconds;
}

/* ----- Actions ----- */
function useAll() {
  if (!settingsReady.value || !hasDisabledRefs.value) return;
  void commit((s) => ({ ...s, disabledDevices: [] })).then(() => rescueFocusAfterAction()); // keeps primaryDevice; clears stale exclusions too
}

function clearMissing() {
  if (!settingsReady.value || probeState.value !== 'ready' || staleCount.value === 0) return;
  void commit((s) => ({
    ...s,
    disabledDevices: s.disabledDevices.filter((r) => refMatchesAnywhere(r)),
    primaryDevice: s.primaryDevice !== null && !refMatchesAnywhere(s.primaryDevice) ? null : s.primaryDevice,
  })).then(() => rescueFocusAfterAction());
}

async function rescan() {
  if (scanBusy.value) return;
  const hadList = hasAdapterList.value;
  refreshingAdapters.value = true;
  if (!hadList) setProbeAnnouncement(t('settings.multiGpu.status.detecting'));
  let r: VulkanAdapters | null = null;
  try {
    r = await getVulkanAdapters(true);
  } catch {
    r = null; // defensive; getVulkanAdapters maps failures to null
  }
  if (disposed) return;
  refreshingAdapters.value = false;
  if (r) {
    adapters.value = r.adapters; // saved settings are never rewritten by a probe
    adaptersLoaded.value = true;
    setProbeAnnouncement(probeMessage());
  } else {
    adaptersLoaded.value = true; // keep the previous list if there is one (state stays 'ready')
    if (!hadList) {
      // A zero-adapter "empty" result is not evidence to keep when a re-scan fails: show unavailable.
      adapters.value = null;
      setProbeAnnouncement(t('settings.multiGpu.status.unavailable')); // with a list, the toast announces the failure
    }
    toast(t('settings.multiGpu.warning.refreshFailed'), 'warning'); // a manual rescan always reports failure
  }
  rescueFocusAfterAction();
}

async function resetAll() {
  if (!canReset.value || resetting) return;
  resetting = true;
  try {
    // Cancel pending slider debounces first so a queued slider commit cannot land after the reset.
    for (const key of Object.keys(sliderTimers) as SliderKey[]) {
      window.clearTimeout(sliderTimers[key]);
      delete sliderTimers[key];
    }
    timeoutDraftDirty.value = false;
    const defaults = cloneMultiGpuSettings(DEFAULT_MULTI_GPU_SETTINGS);
    const seq = ++saveSeq;
    // Optimistic: any edit made while the reset write is queued builds on the defaults.
    settings.value = cloneMultiGpuSettings(defaults);
    syncDrafts(defaults);
    try {
      const eff = await resetMultiGpuSettings(); // writes DEFAULT_MULTI_GPU_SETTINGS through the serialized chain
      if (disposed) return;
      confirmed.value = cloneMultiGpuSettings(eff);
      settingsError.value = null;
      if (seq === saveSeq) {
        applyEffective(eff); // advancedOpen and the probe state are untouched
        lastSavedToastAt = Date.now(); // reset toast is not coalesced; it also restarts the save-toast window
        toast(t('settings.multiGpu.resetDone'), 'success');
      }
    } catch (err) {
      if (disposed) return;
      if (seq === saveSeq) applyEffective(confirmed.value); // timers were cancelled: resync the discarded drafts to the confirmed state
      toast(t('settings.multiGpu.warning.saveFailed', { msg: errMessage(err) }), 'warning');
    }
  } finally {
    resetting = false;
  }
  rescueFocusAfterAction();
}

// Keep both panels mounted so switching preserves focusable controls, drafts and scroll positions.
// Hardware probes only run on the first visit to the graphics panel.
watch(showGraphics, () => {
  getMsaaSupport().then((support) => {
    if (disposed) return;
    msaaLoading.value = false;
    if (!support) return;
    gpuDevice.value = support.device;
    maxMsaa.value = support.counts[support.counts.length - 1] ?? 1;
  });

  setProbeAnnouncement(t('settings.multiGpu.status.detecting')); // initial probe starts with no prior list

  getMultiGpuSettings()
    .then((loaded) => {
      if (disposed) return;
      applyEffective(loaded);
      settingsError.value = null;
      settingsReady.value = true;
      maybeAnnounceInitialProbe();
    })
    .catch((err) => {
      if (disposed) return;
      settingsError.value = errMessage(err);
      settingsReady.value = true; // controls become editable on the defaults; a save overwrites the bad file
      toast(t('settings.multiGpu.warning.loadFailed', { msg: settingsError.value }), 'warning');
      maybeAnnounceInitialProbe();
    });

  getVulkanAdapters()
    .then((r) => {
      if (disposed) return;
      adapters.value = r ? r.adapters : null;
      adaptersLoaded.value = true;
      maybeAnnounceInitialProbe();
    })
    .catch(() => {
      // Defensive: getVulkanAdapters already maps failures to null.
      if (disposed) return;
      adapters.value = null;
      adaptersLoaded.value = true;
      maybeAnnounceInitialProbe();
    });
}, { once: true });

onBeforeUnmount(() => {
  disposed = true;
  motionQuery.removeEventListener('change', onMotionChange);
  window.clearTimeout(announceTimer);
  flushPendingSliders(); // pending slider commits still flush on leave
});
</script>

<template>
  <div class="settings-container" :class="{ 'has-background': backgroundPath }">
    <header class="settings-header">
      <h1 class="md3-headline">{{ t('settings.title') }}</h1>
      <div class="view-switch" role="group" :aria-label="t('settings.title')">
        <button type="button" :aria-pressed="!showGraphics" @click="showGraphics = false">
          <mdui-icon-tune--outlined aria-hidden="true" />
          {{ t('settings.general') }}
        </button>
        <button type="button" :aria-pressed="showGraphics" @click="showGraphics = true">
          <mdui-icon-layers--outlined aria-hidden="true" />
          {{ t('settings.multiGpu.label') }}
        </button>
      </div>
    </header>

    <div v-show="!showGraphics" class="settings-scroll">
      <section class="section-card">
        <h2 class="card-heading">
          <mdui-icon-palette--outlined class="section-icon" aria-hidden="true" />
          {{ t('settings.appearance.label') }}
        </h2>
        <div class="theme-options" role="radiogroup" :aria-label="t('settings.appearance.mode')">
          <label v-for="mode in themeOptions" :key="mode" class="theme-option">
            <input type="radio" name="theme" class="md-sr-only" :value="mode" :checked="themeMode === mode" @change="selectTheme(mode)" />
            <ThemePreview class="theme-preview" :mode="mode" />
            <span class="theme-label">
              {{ t('settings.appearance.' + mode) }}
              <svg v-if="themeMode === mode" width="18" height="18" viewBox="0 0 18 18" aria-hidden="true">
                <circle cx="9" cy="9" r="8" fill="currentColor" />
                <path d="M5 9l3 3 5-6" fill="none" stroke="rgb(var(--mdui-color-surface))" stroke-width="1.8" />
              </svg>
            </span>
          </label>
        </div>
        <div class="setting-item file-row">
          <div class="item-text">
            <span class="item-label">{{ t('settings.background.label') }}</span>
            <span class="item-hint file-name" :title="backgroundPath">{{ backgroundName || t('settings.background.none') }}</span>
          </div>
          <div class="file-actions">
            <button v-if="backgroundPath" type="button" class="icon-action" :title="t('settings.background.clear')"
              :aria-label="t('settings.background.clear')" :disabled="deriving" @click="clearBackground">
              <mdui-icon-close aria-hidden="true" />
            </button>
            <mdui-button variant="tonal" :disabled="deriving" @click="selectBackground">
              <mdui-icon-image--outlined slot="icon" />
              {{ t('settings.background.selectFile') }}
            </mdui-button>
          </div>
        </div>
        <mdui-divider />
        <div class="setting-item">
          <div class="item-text">
            <span class="item-label">{{ t('settings.appearance.wallpaperColor') }}</span>
            <span class="item-hint">{{ !backgroundPath ? t('settings.appearance.needsImage') : t('settings.appearance.wallpaperColorTip') }}</span>
            <span v-if="wallpaperColor && derivedColor" class="item-hint value-text">{{ derivedColor }}</span>
          </div>
          <span class="palette" :title="derivedColor || SEED_COLOR" aria-hidden="true">
            <i v-for="color in ['primary', 'secondary', 'tertiary']" :key="color" :style="{ background: 'rgb(var(--mdui-color-' + color + '))' }" />
          </span>
          <TipSwitch :model-value="wallpaperColor" :label="t('settings.appearance.wallpaperColor')" hide-label
            :disabled="!backgroundPath || deriving" @update:model-value="onWallpaperColorChange" />
        </div>
      </section>

      <section class="section-card">
        <div class="setting-item language-row">
          <mdui-icon-language--outlined class="section-icon" aria-hidden="true" />
          <div class="item-text">
            <h2 class="item-label">{{ t('settings.language.item') }}</h2>
            <span class="item-hint">{{ t('settings.language.hint') }}</span>
          </div>
          <mdui-segmented-button-group selects="single" :value="uiLocale" :aria-label="t('settings.language.item')" @change="onLocaleChange">
            <mdui-segmented-button value="en">English</mdui-segmented-button>
            <mdui-segmented-button value="zh-CN">简体中文</mdui-segmented-button>
          </mdui-segmented-button-group>
        </div>
        <mdui-divider />
        <div class="setting-item file-row">
          <mdui-icon-folder-open--outlined class="section-icon" aria-hidden="true" />
          <div class="item-text">
            <h2 class="item-label">{{ t('settings.outputPath.label') }}</h2>
            <span class="item-hint" :class="{ 'value-text': outputPath }">{{ outputPath || t('settings.outputPath.none') }}</span>
          </div>
          <div class="file-actions">
            <template v-if="outputPath">
              <button type="button" class="icon-action" :title="t('settings.copy')" :aria-label="t('settings.copy')" @click="copyPath">
                <mdui-icon-content-copy aria-hidden="true" />
              </button>
              <button type="button" class="icon-action" :title="t('settings.clear')" :aria-label="t('settings.clear')" @click="clearPath">
                <mdui-icon-close aria-hidden="true" />
              </button>
            </template>
            <mdui-button variant="tonal" @click="selectFolder">{{ t('settings.selectFolder') }}</mdui-button>
          </div>
        </div>
      </section>
    </div>

    <div v-show="showGraphics" class="settings-scroll">
      <section class="section-card">
        <div class="setting-item gpu-device">
          <mdui-icon-memory--outlined class="section-icon" aria-hidden="true" />
          <div class="item-text">
            <h2 class="item-label">{{ gpuDevice || (msaaLoading ? t('settings.multiGpu.status.detecting') : t('settings.graphics.unknown')) }}</h2>
            <span v-if="gpuDevice" class="item-hint">{{ t('settings.graphics.msaa', { max: maxMsaa }) }}</span>
          </div>
          <mdui-button variant="tonal" :disabled="scanBusy" @click="rescan">
            <mdui-icon-refresh slot="icon" aria-hidden="true" />
            {{ scanBusy ? t('settings.multiGpu.refreshing') : t('settings.multiGpu.refresh') }}
          </mdui-button>
        </div>
      </section>

      <section class="section-card" :aria-busy="!settingsReady || undefined">
        <!-- load-error banner (plain text; the toast is the live announcement) -->
        <div v-if="settingsError" class="mg-banner">
          <mdui-icon-warning class="mg-banner-icon" aria-hidden="true"></mdui-icon-warning>
          <span>{{ t('settings.multiGpu.warning.loadFailed', { msg: settingsError }) }}</span>
        </div>
        <mdui-divider v-if="settingsError"></mdui-divider>

        <!-- Row 1: Enable multi-GPU rendering -->
        <div class="setting-item">
          <div class="item-text">
            <span class="item-label">
              {{ t('settings.multiGpu.enable') }}
              <span class="mg-badge mg-badge--inline">{{ t('settings.multiGpu.experimental') }}</span>
            </span>
            <span class="item-hint">{{ t('settings.multiGpu.enableHint') }}</span>
          </div>
          <TipSwitch
            :model-value="settings.enabled"
            :label="t('settings.multiGpu.enable')"
            hide-label
            :disabled="!settingsReady"
            @update:model-value="onEnabledChange" />
        </div>
        <mdui-divider></mdui-divider>

        <div class="setting-item mg-status">
          <div class="item-text">
            <div v-if="settingsReady && probeState === 'ready'" class="codec-summary">
              <span>{{ t('settings.multiGpu.status.detected', { count: sortedAdapters.length }) }}</span>
              <span v-for="{ codec, count } in codecCounts" :key="codec" class="mg-badge" :class="{ 'mg-badge--accent': count >= 2 }">
                {{ codecSegment(codec, count) }}
              </span>
            </div>
            <span v-for="line in statusLines" :key="line" class="item-hint">{{ line }}</span>
            <details v-if="settingsReady && probeState === 'ready'" class="codec-help">
              <summary>{{ t('settings.multiGpu.status.requirements') }}</summary>
              <p class="item-hint">{{ t('settings.multiGpu.status.caveat') }}</p>
            </details>
            <span class="md-sr-only" aria-live="polite" aria-atomic="true">{{ probeAnnouncement }}</span>
          </div>
        </div>

        <!-- Row 3: GPUs to use (probe ready with >= 1 detected adapter) -->
        <template v-if="probeState === 'ready' && sortedAdapters.length > 0">
          <mdui-divider></mdui-divider>
          <div class="setting-item item-block">
            <div class="item-text">
              <span class="item-label">{{ t('settings.multiGpu.devices') }}</span>
              <span class="item-hint">{{ t('settings.multiGpu.devicesHint') }}</span>
            </div>
            <div class="adapter-list" role="group" :aria-label="t('settings.multiGpu.devices')">
              <div
                v-for="a in sortedAdapters"
                :key="a.index"
                class="adapter-row"
                :class="{ 'is-off': isOff(a), 'is-unusable': !!unusableNote(a) }">
                <MdCheckbox
                  :model-value="isParticipating(a)"
                  :label="adapterAria(a)"
                  :disabled="!settingsReady || !!unusableNote(a)"
                  @update:model-value="(v) => onAdapterToggle(a, v)">
                  <div class="adapter-body">
                    <div class="adapter-name-line">
                      <span class="item-label adapter-name" :title="a.name">{{ a.name }}</span>
                      <span class="adapter-index" aria-hidden="true">#{{ a.index }}</span>
                    </div>
                    <div class="adapter-badges">
                      <span class="mg-badge">{{ deviceTypeLabel(a) }}</span>
                      <span v-if="a.h264Encode" class="mg-badge mg-badge--accent">H.264</span>
                      <span v-if="a.hevcEncode" class="mg-badge mg-badge--accent">HEVC</span>
                      <span v-if="primaryTagFor(a)" class="mg-badge mg-badge--accent">{{ primaryTagFor(a) }}</span>
                    </div>
                    <span v-if="isTwin(a)" class="adapter-meta" aria-hidden="true">{{ adapterIds(a) }}</span>
                    <span v-if="unusableNote(a) || cappedNote(a)" class="adapter-note">{{ unusableNote(a) || cappedNote(a) }}</span>
                  </div>
                </MdCheckbox>
              </div>
            </div>
            <div v-if="showStale" class="adapter-stale">
              <span class="adapter-note">{{ t('settings.multiGpu.stale.records', { count: staleCount }) }}</span>
              <mdui-button variant="text" :disabled="!settingsReady" @click="clearMissing">{{ t('settings.multiGpu.stale.clear') }}</mdui-button>
            </div>
          </div>
        </template>

        <!-- Row 4: Primary GPU (conditional: >= 2 participating adapters) -->
        <ConfigReveal :show="showPrimary" :reduced-motion="reducedMotion">
          <mdui-divider></mdui-divider>
          <div class="setting-item row-select primary-row">
            <div class="item-text">
              <span class="item-label">{{ t('settings.multiGpu.primary') }}</span>
              <span class="item-hint">{{ t('settings.multiGpu.primaryHint') }}</span>
              <span v-if="primaryAutoLine" class="item-hint">{{ primaryAutoLine }}</span>
              <span v-if="primaryIntegratedWarn" class="item-hint">{{ t('settings.multiGpu.primaryIntegratedWarn') }}</span>
              <span v-if="primaryUnavailable" class="item-hint">{{ t('settings.multiGpu.primaryUnavailable') }}</span>
            </div>
            <MdSelect
              class="mg-select"
              variant="outlined"
              :model-value="primaryValue"
              :items="primaryItems"
              :title="primarySelectTitle || undefined"
              :label="t('settings.multiGpu.primary')"
              :disabled="!settingsReady"
              @update:model-value="onPrimaryChange" />
          </div>
        </ConfigReveal>

        <!-- Row 5: Advanced disclosure -->
        <mdui-divider></mdui-divider>
        <button
          ref="advancedToggleEl"
          type="button"
          class="setting-item advanced-toggle"
          :disabled="!settingsReady"
          :aria-expanded="advancedOpen"
          aria-controls="multi-gpu-advanced"
          @click="advancedOpen = !advancedOpen">
          <span class="item-text">
            <span class="item-label">{{ t('settings.multiGpu.advanced.label') }}</span>
            <span class="item-hint">{{ advancedHintText }}</span>
          </span>
          <mdui-icon-chevron-right class="advanced-chevron" :class="{ 'is-open': advancedOpen }" aria-hidden="true"></mdui-icon-chevron-right>
        </button>

        <!-- Row 6: Advanced body (lazy-mounted, flat rows, divider-led) -->
        <div id="multi-gpu-advanced">
          <ConfigReveal :show="advancedOpen" :reduced-motion="reducedMotion">
            <div class="advanced-body" role="group" :aria-label="t('settings.multiGpu.advanced.label')">
              <mdui-divider></mdui-divider>
              <!-- 6.1 Include integrated GPUs -->
              <div class="setting-item">
                <div class="item-text">
                  <span class="item-label">{{ t('settings.multiGpu.advanced.includeIntegrated') }}</span>
                  <span class="item-hint">{{ t('settings.multiGpu.advanced.includeIntegratedHint') }}</span>
                </div>
                <TipSwitch
                  :model-value="settings.includeIntegrated"
                  :label="t('settings.multiGpu.advanced.includeIntegrated')"
                  hide-label
                  :disabled="!settingsReady"
                  @update:model-value="onIncludeIntegratedChange" />
              </div>
              <mdui-divider></mdui-divider>
              <!-- 6.2 Maximum GPUs -->
              <div class="setting-item row-select">
                <div class="item-text">
                  <span class="item-label">{{ t('settings.multiGpu.advanced.maxDevices') }}</span>
                  <span class="item-hint">{{ t('settings.multiGpu.advanced.maxDevicesHint') }}</span>
                  <span v-if="maxDevicesDerived" class="item-hint">{{ maxDevicesDerived }}</span>
                </div>
                <MdSelect
                  class="mg-select"
                  variant="outlined"
                  :model-value="maxDevicesValue"
                  :items="maxDevicesItems"
                  :label="t('settings.multiGpu.advanced.maxDevices')"
                  :disabled="!settingsReady"
                  @update:model-value="onMaxDevicesChange" />
              </div>
              <mdui-divider></mdui-divider>
              <!-- 6.3 Calibration sample (s) -->
              <div class="setting-item item-block slider-row">
                <div class="slider-head">
                  <span class="item-label">{{ t('settings.multiGpu.advanced.sample') }}</span>
                  <span class="slider-value" aria-hidden="true">{{ formatSeconds1(sliderDrafts.sampleSeconds) }}</span>
                </div>
                <span class="item-hint">{{ t('settings.multiGpu.advanced.sampleHint') }}</span>
                <MdSlider
                  class="mg-slider"
                  :model-value="sliderDrafts.sampleSeconds"
                  :min="MULTI_GPU_UI_RANGES.schedule.sampleSeconds.min"
                  :max="MULTI_GPU_UI_RANGES.schedule.sampleSeconds.max"
                  :step="MULTI_GPU_UI_RANGES.schedule.sampleSeconds.step"
                  :label="t('settings.multiGpu.advanced.sample')"
                  :labelFormatter="formatSeconds1"
                  :disabled="!settingsReady"
                  @update:model-value="(v) => onDraft('sampleSeconds', v)" />
                <span class="item-hint">{{ sampleMinOutput }}</span>
              </div>
              <mdui-divider></mdui-divider>
              <!-- 6.4 Primary block target (s) -->
              <div class="setting-item item-block slider-row">
                <div class="slider-head">
                  <span class="item-label">{{ t('settings.multiGpu.advanced.primaryChunk') }}</span>
                  <span class="slider-value" aria-hidden="true">{{ formatSeconds1(sliderDrafts.primaryChunkSeconds) }}</span>
                </div>
                <span class="item-hint">{{ t('settings.multiGpu.advanced.primaryChunkHint') }}</span>
                <MdSlider
                  class="mg-slider"
                  :model-value="sliderDrafts.primaryChunkSeconds"
                  :min="MULTI_GPU_UI_RANGES.schedule.primaryChunkSeconds.min"
                  :max="MULTI_GPU_UI_RANGES.schedule.primaryChunkSeconds.max"
                  :step="MULTI_GPU_UI_RANGES.schedule.primaryChunkSeconds.step"
                  :label="t('settings.multiGpu.advanced.primaryChunk')"
                  :labelFormatter="formatSeconds1"
                  :disabled="!settingsReady"
                  @update:model-value="(v) => onDraft('primaryChunkSeconds', v)" />
              </div>
              <mdui-divider></mdui-divider>
              <!-- 6.5 Auxiliary block target (s) -->
              <div class="setting-item item-block slider-row">
                <div class="slider-head">
                  <span class="item-label">{{ t('settings.multiGpu.advanced.auxChunk') }}</span>
                  <span class="slider-value" aria-hidden="true">{{ formatSeconds1(sliderDrafts.auxChunkSeconds) }}</span>
                </div>
                <span class="item-hint">{{ t('settings.multiGpu.advanced.auxChunkHint') }}</span>
                <MdSlider
                  class="mg-slider"
                  :model-value="sliderDrafts.auxChunkSeconds"
                  :min="MULTI_GPU_UI_RANGES.schedule.auxChunkSeconds.min"
                  :max="MULTI_GPU_UI_RANGES.schedule.auxChunkSeconds.max"
                  :step="MULTI_GPU_UI_RANGES.schedule.auxChunkSeconds.step"
                  :label="t('settings.multiGpu.advanced.auxChunk')"
                  :labelFormatter="formatSeconds1"
                  :disabled="!settingsReady"
                  @update:model-value="(v) => onDraft('auxChunkSeconds', v)" />
              </div>
              <mdui-divider></mdui-divider>
              <!-- 6.6 Keyframe interval (s) -->
              <div class="setting-item item-block slider-row">
                <div class="slider-head">
                  <span class="item-label">{{ t('settings.multiGpu.advanced.keyframe') }}</span>
                  <span class="slider-value" aria-hidden="true">{{ formatWholeSeconds(sliderDrafts.keyframeIntervalSeconds) }}</span>
                </div>
                <span class="item-hint">{{ t('settings.multiGpu.advanced.keyframeHint') }}</span>
                <MdSlider
                  class="mg-slider"
                  :model-value="sliderDrafts.keyframeIntervalSeconds"
                  :min="MULTI_GPU_UI_RANGES.keyframeIntervalSeconds.min"
                  :max="MULTI_GPU_UI_RANGES.keyframeIntervalSeconds.max"
                  :step="MULTI_GPU_UI_RANGES.keyframeIntervalSeconds.step"
                  :label="t('settings.multiGpu.advanced.keyframe')"
                  :labelFormatter="formatWholeSeconds"
                  :disabled="!settingsReady"
                  @update:model-value="(v) => onDraft('keyframeIntervalSeconds', v)" />
                <span class="item-hint">{{ keyframeEffective }}</span>
              </div>
              <mdui-divider></mdui-divider>
              <!-- 6.7 Preflight timeout (s) -->
              <div class="setting-item row-field">
                <div class="item-text">
                  <span class="item-label">{{ t('settings.multiGpu.advanced.preflight') }}</span>
                  <span class="item-hint">{{ t('settings.multiGpu.advanced.preflightHint') }}</span>
                </div>
                <MdTextField
                  class="timeout-field"
                  variant="outlined"
                  type="number"
                  :min="MULTI_GPU_UI_RANGES.preflightTimeoutSeconds.min"
                  :max="MULTI_GPU_UI_RANGES.preflightTimeoutSeconds.max"
                  :step="MULTI_GPU_UI_RANGES.preflightTimeoutSeconds.step"
                  :label="t('settings.multiGpu.advanced.preflight')"
                  :model-value="timeoutDraft"
                  :disabled="!settingsReady"
                  @update:model-value="onTimeoutInput"
                  @change="onTimeoutCommit"
                  @focusout="onTimeoutCommit" />
              </div>
              <mdui-divider></mdui-divider>
              <!-- 6.8 Worker profiling -->
              <div class="setting-item">
                <div class="item-text">
                  <span class="item-label">{{ t('settings.multiGpu.advanced.profile') }}</span>
                  <span class="item-hint">{{ t('settings.multiGpu.advanced.profileHint') }}</span>
                </div>
                <TipSwitch
                  :model-value="settings.workerProfile"
                  :label="t('settings.multiGpu.advanced.profile')"
                  hide-label
                  :disabled="!settingsReady"
                  @update:model-value="onWorkerProfileChange" />
              </div>
            </div>
          </ConfigReveal>
        </div>

        <div class="setting-actions">
          <mdui-button variant="text" :disabled="!settingsReady || !hasDisabledRefs" @click="useAll">
            {{ t('settings.multiGpu.useAll') }}
          </mdui-button>
          <mdui-button variant="text" :disabled="!canReset" @click="resetAll">
            <mdui-icon-autorenew slot="icon" aria-hidden="true"></mdui-icon-autorenew>
            {{ t('settings.multiGpu.reset') }}
          </mdui-button>
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped lang="scss">
@use './styles/breakpoints' as bp;
@use './styles/motion' as mo;
@use './styles/states' as st;

.settings-container {
  --gutter: 20px;
  --line: rgba(var(--mdui-color-outline-variant), .52);
  width: 100%;
  max-width: 900px;
  height: 100%;
  margin: 0 auto;
  display: flex;
  flex-direction: column;
  color: rgb(var(--mdui-color-on-surface));

  h1, h2, p { margin: 0; }
  mdui-divider { margin-inline: var(--gutter); opacity: .55; }
  .tip-switch { flex-shrink: 0; gap: 0; }
}

.settings-header,
.view-switch,
.view-switch button,
.card-heading,
.theme-label,
.file-actions,
.palette,
.codec-summary {
  display: flex;
  align-items: center;
}

.settings-header {
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 10px;
  padding: 22px 26px 18px;
  h1 { font-weight: 600; }
}
.has-background .settings-header {
  background: linear-gradient(rgb(var(--mdui-color-background)), rgba(var(--mdui-color-background), .82) 75%, transparent);
}

.view-switch {
  padding: 4px;
  gap: 2px;
  border-radius: 28px;
  background: rgb(var(--mdui-color-surface-container));
  button {
    @include st.interactive;
    @include mo.effects((background-color, color));
    border: 0;
    border-radius: inherit;
    background: transparent;
    color: rgb(var(--mdui-color-on-surface-variant));
    font: inherit;
    font-weight: 500;
    gap: 7px;
    padding: 0 18px;
    min-height: 38px;
    > * { font-size: 19px; }
    &[aria-pressed='true'] {
      color: rgb(var(--mdui-color-on-primary));
      background: rgb(var(--mdui-color-primary));
    }
  }
}

.settings-scroll {
  flex: 1;
  overflow-y: auto;
  padding: 0 24px 24px;
  scroll-padding-block: 12px;
}

.section-card {
  background: rgb(var(--mdui-color-surface-container));
  border: 1px solid var(--line);
  border-radius: 22px;
  overflow: hidden;
  @include mo.enter-rise(8px);
  & + & { margin-top: 16px; animation-delay: 45ms; }
}

.card-heading {
  gap: 10px;
  padding: 17px var(--gutter) 14px;
  font-size: 1.0625rem;
  line-height: 24px;
  font-weight: 600;
}
.section-icon {
  flex: none;
  font-size: 1.375rem;
  color: rgb(var(--mdui-color-primary));
}

.theme-options {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 14px;
  margin: 0 var(--gutter) 4px;
}
.theme-option {
  @include st.interactive;
  @include mo.effects((background-color, border-color));
  padding: 4px;
  border-radius: 16px;
  border: 2px solid transparent;
  background: rgb(var(--mdui-color-surface-container-highest));
  &:hover { border-color: rgb(var(--mdui-color-outline)); }
  &:has(:checked) {
    background: rgba(var(--mdui-color-primary), .16);
    color: rgb(var(--mdui-color-primary));
    border-color: currentColor;
  }
  &:has(:focus-visible) { outline: 2px solid rgb(var(--mdui-color-primary)); outline-offset: 2px; }
}
.theme-preview {
  display: block;
  width: 100%;
  aspect-ratio: 2.5;
  border-radius: 10px;
}
.theme-label {
  justify-content: space-between;
  gap: 3px;
  font-weight: 500;
  padding: 9px 8px 4px;
  svg { flex: none; }
}

.file-actions { gap: 4px; }
.icon-action {
  @include st.interactive;
  display: grid;
  place-items: center;
  width: 40px;
  height: 40px;
  font-size: 20px;
  border-radius: 50%;
  color: rgb(var(--mdui-color-on-surface-variant));
  background: none;
  border: 0;
}
.palette i {
  width: 21px;
  height: 21px;
  border-radius: 50%;
  border: 2px solid rgb(var(--mdui-color-surface-container));
  & + i { margin-left: -5px; }
}
.value-text {
  font-family: 'Roboto Mono', 'Consolas', monospace;
  user-select: text;
  overflow-wrap: anywhere;
}
.file-name { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }

/* ===== Setting Item ===== */
.setting-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 16px var(--gutter);
  min-height: 56px;
}

.setting-item.item-block {
  flex-direction: column;
  align-items: stretch;
}

.item-text {
  display: flex;
  flex-direction: column;
  gap: 2px;
  flex: 1;
  min-width: 0;
}

.item-label {
  font-weight: 500;
  font-size: var(--mdui-typescale-body-large-size);
  line-height: var(--mdui-typescale-body-large-line-height);
  color: rgb(var(--mdui-color-on-surface));
}

.item-hint {
  font-size: .8125rem;
  line-height: 1.45;
  color: rgb(var(--mdui-color-on-surface-variant));
  min-width: 0;
}

/* ===== Actions ===== */
.setting-actions {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 8px;
  padding: 8px 16px 12px;
  flex-wrap: wrap;
  border-top: 1px solid var(--line);
}

/* ===== Multi-GPU ===== */
.mg-banner {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 12px 20px;
  /* Same tokens as the global .toast-warning tint (main.css). */
  background: rgb(var(--mdui-color-warning-container));
  color: rgb(var(--mdui-color-on-warning-container));
  font-size: var(--mdui-typescale-body-small-size);
  line-height: var(--mdui-typescale-body-small-line-height);

  .mg-banner-icon {
    flex: 0 0 auto;
    margin-top: 1px;
    font-size: 1.125rem;
  }
  /* Backend messages embed an unbreakable absolute path; let it wrap inside the card. */
  > span {
    min-width: 0;
    overflow-wrap: anywhere;
  }
}

.gpu-device .item-label { overflow-wrap: anywhere; }
.mg-status .item-text { gap: 6px; }
.codec-summary { gap: 6px 10px; flex-wrap: wrap; font-weight: 500; }
.codec-help summary {
  color: rgb(var(--mdui-color-primary));
  cursor: pointer;
  width: fit-content;
  font-size: .8125rem;
  @include st.focus-ring;
}
.codec-help p { padding-top: 4px; }

/* Status and Primary hints interpolate GPU names; an unbroken name must wrap inside the card. */
.mg-status .item-hint,
.row-select .item-hint,
.row-field .item-hint { overflow-wrap: anywhere; }

/* Rows with a trailing select / field. Target ::part from the parent row, never from
   a class on the wrapper root (a nested :deep(mdui-select)::part would become a
   descendant selector and match nothing). */
.row-select,
.row-field { flex-wrap: wrap; }

.row-select {
  :deep(mdui-select)::part(text-field__label) { display: none; }
  :deep(mdui-select)::part(text-field__container) { border-radius: var(--mdui-shape-corner-small); }
  :deep(mdui-select)::part(text-field__input) {
    padding-block: 5px;
    font-size: var(--mdui-typescale-body-large-size);
    text-overflow: ellipsis;
  }
}

.row-field {
  :deep(mdui-text-field)::part(label) { display: none; }
  :deep(mdui-text-field)::part(container) { border-radius: var(--mdui-shape-corner-small); }
  :deep(mdui-text-field)::part(input) {
    padding-block: 5px;
    font-size: var(--mdui-typescale-body-large-size);
  }
}

.mg-select { flex: 0 1 220px; width: 220px; min-width: 0; }
/* Primary GPU names are long; let the select take spare width and cap it so text stays readable. */
.primary-row .mg-select { flex: 1 1 220px; width: auto; max-width: 320px; }
.timeout-field { flex: 0 0 140px; width: 140px; min-width: 0; }

/* Badges — metrics from TasksView's GPU badge (h 22, full radius, label-medium, 12px/500).
   Two treatments only: neutral (type, Experimental) and accent (codecs, primary tags). */
.mg-badge {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  height: 22px;
  padding: 0 8px;
  border-radius: var(--mdui-shape-corner-full);
  font-size: var(--mdui-typescale-label-medium-size);
  font-weight: var(--mdui-typescale-label-medium-weight);
  line-height: 1;
  white-space: nowrap;
  color: rgb(var(--mdui-color-on-surface-variant));
  background: rgba(var(--mdui-color-on-surface-variant), 0.1);
}
.mg-badge--accent {
  color: rgb(var(--mdui-color-primary));
  background: rgba(var(--mdui-color-primary), 0.12);
}
.mg-badge--inline { margin-left: 6px; }

/* Device list */
.adapter-list {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 280px), 1fr));
  gap: 8px;
}
.adapter-row {
  display: flex;
  align-items: flex-start;
  min-width: 0;
  padding: 2px 10px 2px 2px;
  border-radius: 12px;
  background: rgb(var(--mdui-color-surface-container-high));
}
.adapter-body {
  display: flex;
  flex-direction: column;
  gap: 3px;
  flex: 1;
  min-width: 0;
  text-align: left;
  /* Slotted into mdui-checkbox's part="label", which inherits label-large weight 500 / tracking.
     Reset to body weight so device names match the card's other item labels and hints. */
  font-weight: var(--mdui-typescale-body-large-weight);
  letter-spacing: normal;
}
.adapter-name-line { display: flex; align-items: baseline; gap: 8px; min-width: 0; }
.adapter-name { min-width: 0; overflow-wrap: anywhere; }
.adapter-index {
  flex: 0 0 auto;
  margin-left: auto;
  font-family: 'Roboto Mono', 'Consolas', monospace;
  font-size: var(--mdui-typescale-body-small-size);
  line-height: var(--mdui-typescale-body-small-line-height);
  font-variant-numeric: tabular-nums;
  color: rgb(var(--mdui-color-on-surface-variant));
}
/* mdui-checkbox is an inline-flex host whose internal <label> is inline-flex with
   align-items:center; its 40 px control <i> is a sibling of the slotted body. Let the host
   fill the row and top-align the control on the name line so long names/badges wrap beside
   it instead of centring against multi-line text. The 24 px glyph is centred in the 40 px
   control, so flex-start plus a 2 px top margin lands it on the 24 px name line's centre
   (the slot's 10 px top padding puts the name line centre 22 px below the label top). */
.adapter-row :deep(mdui-checkbox) {
  flex: 1 1 auto;
  min-width: 0;
}
.adapter-row :deep(mdui-checkbox)::part(control) {
  align-self: flex-start;
  margin-top: 0.125rem;
}
/* mdui dims a disabled checkbox's label to 38% on-surface; keep the row's readable tokens
   instead (the disabled checkbox glyph and the row note carry the state). */
.adapter-row :deep(mdui-checkbox[disabled])::part(label) { color: rgb(var(--mdui-color-on-surface-variant)); }

.adapter-badges { display: flex; flex-wrap: wrap; gap: 6px; }
.adapter-meta,
.adapter-note {
  font-size: var(--mdui-typescale-body-small-size);
  line-height: var(--mdui-typescale-body-small-line-height);
  color: rgb(var(--mdui-color-on-surface-variant));
}
.adapter-meta {
  font-family: 'Roboto Mono', 'Consolas', monospace;
  font-variant-numeric: tabular-nums;
}
.adapter-row.is-off .adapter-name,
.adapter-row.is-unusable .adapter-name { color: rgb(var(--mdui-color-on-surface-variant)); }
/* Sibling after `.adapter-list` in the item-block (outside the GPU-choice group); negative
   margin offsets the block gap so the note sits close to the list it explains. */
.adapter-stale { display: flex; align-items: center; flex-wrap: wrap; gap: 4px 8px; margin-top: -8px; }
.adapter-stale .adapter-note { flex: 1 1 auto; min-width: 0; }

/* Advanced disclosure (flat — no recessed surface, no subgroup captions) */
.advanced-toggle {
  width: 100%;
  border: 0;
  background: transparent;
  font: inherit;
  text-align: left;
  color: inherit;
  @include st.interactive;

  &:focus-visible { outline-offset: -2px; } // .section-card overflow:hidden clips a +2px ring
  &:disabled { cursor: default; opacity: 0.5; }
}
.advanced-chevron {
  flex: 0 0 auto;
  font-size: 1.5rem;
  color: rgb(var(--mdui-color-on-surface-variant));
  @include mo.spatial(transform);
  &.is-open { transform: rotate(90deg); }
}

/* Slider rows — readout typography copied from ConfigView .slider-head / .line-value */
.slider-row { gap: 4px; }
.slider-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 12px;
}
.slider-value {
  flex: 0 0 auto;
  min-width: 3.5rem;
  text-align: right;
  font-family: 'Roboto Mono', 'Consolas', monospace;
  font-size: var(--mdui-typescale-body-medium-size);
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  color: rgb(var(--mdui-color-primary));
}
.mg-slider { display: block; width: 100%; margin-top: 2px; }

/* ===== Responsive ===== */
@include bp.below-expanded {
  .settings-container { --gutter: 16px; }
  .settings-header { padding: 16px; }
  .view-switch button { gap: 4px; padding-inline: 12px; }
  .settings-scroll { padding: 0 16px 16px; }
  .theme-options { gap: 8px; }
  .theme-preview { aspect-ratio: 1.9; }
  .theme-label { padding-inline: 3px; }
  .setting-item { gap: 12px; padding: 14px var(--gutter); }
  .language-row, .file-row, .gpu-device { flex-wrap: wrap; }
  .language-row .item-text, .gpu-device .item-text { flex-basis: 150px; }
  .file-row .item-text { flex-basis: 140px; }
  .file-actions, .language-row mdui-segmented-button-group, .gpu-device mdui-button { margin-left: auto; }
  .setting-actions { padding: 8px 16px 12px; }
  .mg-banner { padding: 12px 16px; }
  .row-select .mg-select,
  .primary-row .mg-select,
  .row-field .timeout-field { flex: 1 1 100%; width: 100%; max-width: none; }
  .slider-head { gap: 8px; }
}

@include bp.compact {
  .settings-container { --gutter: 14px; }
  .settings-header { padding: 14px 12px; }
  .settings-scroll { padding-inline: 10px; }
  .theme-options { gap: 6px; }
  .theme-option { padding: 2px; border-radius: 14px; }
  .theme-preview { aspect-ratio: 1.45; }
  .theme-label { justify-content: center; padding: 6px 0 3px; font-size: .8125rem; }
  .theme-label svg { width: 15px; height: 15px; }
  .setting-item { gap: 10px; }
}

@media (max-width: 390px) {
  .view-switch button > *, .palette { display: none; }
  .theme-label { font-size: .75rem; }
}
</style>
