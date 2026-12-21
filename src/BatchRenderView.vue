<i18n>
en:
  title: Batch Render
  chart-file: Chart file
  select-charts: Select Charts
  select-preset: Select Preset
  add-files: Add Files
  add-folder: Add Folder
  clear-list: Clear All
  clear-done: Clear Completed
  start-render: Start Render
  stop-render: Stop
  retry-failed: Retry Failed
  bulk-edit: Bulk Edit
  name: Name
  level: Level
  charter: Charter
  status: Status
  pending: Ready
  rendering: Rendering
  done: Done
  failed: Failed
  total-selected: "Total selected: {count}"
  all: All
  none: None
  configure: Global Config
  save: Save
  actions: Actions
  close: Close
  total-charts: "Total: {count}"
  select-all: Select All
  select-item: "Select {name}"
  deselect-all: Deselect All
  progress: Progress
  eta: ETA
  no-charts: Drag and drop chart folders/files here, or use the buttons above to add them.
  no-results: No results found
  search-placeholder: Search charts, charter or level...
  selected: "Selected: {count}"
  filtered-results: "Filtered: {count}"
  add-files-failed: Failed to add files
  no-charts-found: No charts found in folder
  charts-added: "{count} charts added"
  add-folder-failed: Failed to add folder
  no-charts-selected: No charts selected
  batch-completed: "Batch completed: {count} rendered"
  batch-stopped: "Batch queue stopped"
  ffmpeg-not-found: FFmpeg not found
  chart-info-missing: Chart info missing
  adding-charts: Adding...
  invalid-chart-file: Invalid chart file
  file-type-error: "File type error: {message}"
  config-saved: "Configuration saved"
  chart-name: Chart Name
  composer: Composer
  illustrator: Illustrator
  background-dim: Background Dim
  hold_cover: Hold Partial Cover
  tip: Tip
  aspect: Aspect Ratio
  width: Width
  height: Height
  dim: Background Dim
  preview: Preview
  edit: Edit
  chart-info: Chart Info
  bulk-edit-title: Bulk Edit Settings
  bulk-edit-hint: Leave fields blank to keep their original values.
  hold-keep: Keep
  hold-on: On
  hold-off: Off
  field-required: Fill in the name, level and charter first
  demo: Demo
  more-actions: More actions
  confirm: OK
  cancel: Cancel
  delete-selected: "Delete selected ({count})"
  delete-selected-confirm: "Delete the {count} selected charts?"
  delete: Delete
  no-cover: No illustration
zh-CN:
  title: 批量渲染
  chart-file: 谱面文件
  select-charts: 选择谱面
  select-preset: 选择预设
  add-files: 添加文件
  add-folder: 添加文件夹
  clear-list: 清空全部
  clear-done: 清除已完成
  start-render: 开始渲染
  stop-render: 停止渲染
  retry-failed: 重试失败项
  bulk-edit: 批量编辑
  name: 名称
  level: 难度
  charter: 谱师
  status: 状态
  pending: 已就绪
  rendering: 渲染中
  done: 已完成
  failed: 失败
  actions: 操作
  total-selected: "已选择: {count}"
  all: 全选
  none: 取消全选
  configure: 全局渲染配置
  close: 关闭
  total-charts: "总计: {count}"
  select-all: 全选
  select-item: "选择 {name}"
  deselect-all: 取消全选
  progress: 进度
  eta: 预计
  no-charts: 将谱面文件或文件夹拖拽至此，或使用上方按钮添加
  no-results: 未找到相关谱面
  search-placeholder: 搜索谱面名称、谱师或难度...
  selected: "已选择 {count} 项"
  filtered-results: "筛选结果: {count}"
  save: 保存
  add-files-failed: 添加文件失败
  no-charts-found: 未找到有效谱面文件
  charts-added: "成功添加 {count} 个谱面"
  add-folder-failed: 添加文件夹失败
  no-charts-selected: 未选择任何谱面
  batch-completed: "批量任务完成，共处理 {count} 个谱面"
  batch-stopped: "已停止队列"
  ffmpeg-not-found: 未找到 FFmpeg 环境
  chart-info-missing: 谱面信息缺失
  adding-charts: 解析中...
  invalid-chart-file: 无效的谱面文件
  file-type-error: "文件类型错误: {message}"
  config-saved: "配置已保存"
  chart-name: 谱面名称
  composer: 作曲家
  illustrator: 插画师
  background-dim: 背景暗度
  hold_cover: Hold 头部遮罩
  aspect: 宽高比
  tip: 提示信息 (Tip)
  width: 宽
  height: 高
  dim: 背景昏暗程度
  preview: 预览
  edit: 编辑
  chart-info: 谱面信息
  bulk-edit-title: 批量编辑属性
  bulk-edit-hint: 未填写的项将保持每个谱面原有的设置不变。
  hold-keep: 保持
  hold-on: 开启
  hold-off: 关闭
  field-required: 请先填写谱面名称、难度与谱师
  demo: 演示
  more-actions: 更多操作
  confirm: 确定
  cancel: 取消
  delete-selected: "删除选中 ({count})"
  delete-selected-confirm: "确定删除选中的 {count} 个谱面？"
  delete: 删除
  no-cover: 无插画
</i18n>

<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, reactive, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import { convertFileSrc, invoke } from '@tauri-apps/api/core';
import { getOutputPathArg } from './outputPath';
import { open } from '@tauri-apps/plugin-dialog';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import moment from 'moment';

import { toast, toastError } from './common';
import type { ChartInfo, RenderConfig } from './model';
import ConfigView from '@/components/ConfigView.vue';
import ChartLoadingPreview from '@/components/ChartLoadingPreview.vue';
import MdCheckbox from '@/components/md/MdCheckbox.vue';
import MdSlider from '@/components/md/MdSlider.vue';
import MdSwitch from '@/components/md/MdSwitch.vue';
import MdTextField from '@/components/md/MdTextField.vue';

const { t } = useI18n();

interface BatchChart {
  id: string;
  path: string;
  name: string;
  level: string;
  charter: string;
  status: 'pending' | 'rendering' | 'done' | 'failed';
  selected: boolean;
  error?: string;
  chartInfo?: ChartInfo;
  aspectWidth?: string;
  aspectHeight?: string;
}

const charts = ref<BatchChart[]>([]);
const selectedPreset = ref<string>('default');
const presets = ref<{ name: string }[]>([]);
const configViewRef = ref<InstanceType<typeof ConfigView> | null>(null);
const configDialog = ref(false);
const bulkEditDialog = ref(false);
const editingChartId = ref<string | null>(null);
const editingChart = computed(() => (editingChartId.value ? charts.value.find((c) => c.id === editingChartId.value) : undefined));
const previewRef = ref<InstanceType<typeof ChartLoadingPreview> | null>(null);

/**
 * The chart-info surface is not a dialog any more: clicking a card expands that card
 * over the whole grid, so the panel is pinned to the card's own position and grows out
 * of it (`panelOrigin` is the card centre relative to the grid area).
 */
const panelOpen = ref(false);
const panelOrigin = ref('50% 50%');
const mainRef = ref<HTMLElement>();
const panelRef = ref<HTMLElement>();

/** Height of the panel's title bar, and width of the controls column inside it. */
const PANEL_BAR_HEIGHT = 52;
const PANEL_CONTROLS_WIDTH = 300;
const PANEL_STACK_BELOW = 840;

/**
 * The panel is sized to the card rather than stretched over the grid: at the card's own
 * aspect the scene has nothing to letterbox, and the window ends up exactly as large as
 * what it shows.
 */
const panelBox = ref<{ width: number; height: number } | null>(null);

function measurePanel() {
  const area = mainRef.value;
  const chart = editingChart.value;
  if (!area || !chart?.chartInfo) return;
  const rect = area.getBoundingClientRect();
  // Below the stacked breakpoint the controls sit under the scene, so the panel fills.
  if (rect.width < PANEL_STACK_BELOW) { panelBox.value = null; return; }
  const aspect = tryParseAspect(chart.aspectWidth, chart.aspectHeight) ?? chart.chartInfo.aspectRatio ?? 16 / 9;
  let height = rect.height;
  let width = (height - PANEL_BAR_HEIGHT) * aspect + PANEL_CONTROLS_WIDTH;
  if (width > rect.width) {
    width = rect.width;
    height = (width - PANEL_CONTROLS_WIDTH) / aspect + PANEL_BAR_HEIGHT;
  }
  panelBox.value = { width: Math.round(width), height: Math.round(height) };
}

/** Card whose delete affordance was revealed by a right-click. */
const menuCardId = ref<string | null>(null);
/** True while a left-button drag is painting the selection across cards. */
const dragSelecting = ref(false);

const isRenderingQueue = ref(false);
/** Mirrors `<mdui-dropdown>`'s state so the caret can point at the menu. */
const actionsOpen = ref(false);
const renderMsg = ref('');
const renderProgress = ref<number>(0);

const bulkEditData = ref({
  aspectWidth: '',
  aspectHeight: '',
  backgroundDim: null as number | null,
  holdCover: null as boolean | null,
});

const isAddingFiles = ref(false);
const isAddingFolder = ref(false);
const searchQuery = ref('');

const holdCoverValue = computed({
  get: () => bulkEditData.value.holdCover === null ? 'keep' : bulkEditData.value.holdCover ? 'on' : 'off',
  set: (v: string) => {
    if (v === 'keep') bulkEditData.value.holdCover = null;
    else bulkEditData.value.holdCover = v === 'on';
  },
});

function generateId() {
  return Math.random().toString(36).substring(2, 9);
}

async function previewChart(id: string) {
  const chart = charts.value.find((c) => c.id === id);
  if (!chart?.chartInfo) return toast(t('chart-info-missing'), 'error');
  try {
    const config = await buildRenderParams();
    await invoke('preview_chart', {
      params: { path: chart.path, info: chart.chartInfo, config: { ...config, autoplay: true } },
    });
  } catch (error) {
    toastError(error);
  }
}

/*
 * The Rust Vulkan encoder is constant-QP and supports H.264/HEVC.  Batch
 * rendering reuses the exact same existing controls as ConfigView; these
 * helpers only normalize the RenderConfig the backend actually consumes (no
 * new fields or UI options).
 */
const VULKAN_CODEC = 'h264';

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

/**
 * Map the existing Encoder / Video Codec / Hardware Acceleration / Bitrate
 * controls onto the Rust Vulkan encoder's parameters before queueing a task.
 */
function normalizeRenderConfig(cfg: RenderConfig): RenderConfig {
  const videoCodec = cfg.videoCodec || VULKAN_CODEC;
  const hwAccel = cfg.hardwareAccel !== false;
  // Keep the user's encoder choice: "vulkan" also selects ffmpeg's
  // hevc_vulkan/av1_vulkan encoders when the built-in session is unavailable.
  // The backend gates the Rust encoder by codec (H.264/HEVC, AV1 explicit).
  const encoder = cfg.encoder || 'auto';
  let bitrateControl = (cfg.bitrateControl || 'CRF').toUpperCase() === 'CBR' ? 'CBR' : 'CRF';
  let bitrate = (cfg.bitrate || '28').trim();
  const [width, height] = cfg.resolution?.length === 2 ? cfg.resolution : [1920, 1080];
  const fps = cfg.fps || 60;
  const builtinVulkan =
    hwAccel &&
    (videoCodec === 'h264' || videoCodec === 'hevc') &&
    (encoder === 'auto' || encoder === 'vulkan');
  const vulkanEligible =
    builtinVulkan || (hwAccel && videoCodec === 'av1' && encoder === 'vulkan');
  // Built-in H.264/HEVC sessions are constant-QP only; mirror ConfigView's conversion.
  if (builtinVulkan && bitrateControl === 'CBR') {
    bitrate = String(resolveVulkanQp('CBR', bitrate, width, height, fps));
    bitrateControl = 'CRF';
  }
  const normalizedBitrate = vulkanEligible && bitrateControl === 'CRF'
    ? String(resolveVulkanQp(bitrateControl, bitrate, width, height, fps))
    : bitrate;
  const multiGpu =
    !!cfg.multiGpu &&
    hwAccel &&
    (videoCodec === 'h264' || videoCodec === 'hevc') &&
    (encoder === 'auto' || encoder === 'vulkan');
  const audioFormat = (cfg.audioFormat || 'flac').toLowerCase();
  // FLAC and Opus only mux into MP4; the backend silently falls back too.
  const video = !!cfg.video && audioFormat !== 'flac' && audioFormat !== 'opus';
  const sampleRateLimit: Record<string, number> = { mp3: 48000, opus: 48000, aac: 96000 };
  const maxRate = sampleRateLimit[audioFormat] ?? Infinity;
  const targetAudio = cfg.targetAudio > maxRate ? 48000 : cfg.targetAudio;
  const legacy = cfg as RenderConfig & { scoreAmin?: boolean };
  const scoreAim = legacy.scoreAim ?? legacy.scoreAmin ?? false;
  return {
    ...cfg,
    videoCodec,
    hardwareAccel: hwAccel,
    encoder,
    bitrateControl,
    bitrate: normalizedBitrate,
    multiGpu,
    audioFormat,
    video,
    targetAudio,
    scoreAim,
  };
}

function loadDefaultConfig(): RenderConfig {
  const saved = localStorage.getItem('defaultRenderConfig');
  if (saved) {
    try {
      const parsed = JSON.parse(saved) as RenderConfig | null;
      if (parsed) return normalizeRenderConfig(parsed);
    } catch { /* empty */ }
  }
  return normalizeRenderConfig({
    resolution: [1920, 1080], ffmpegPreset: 'medium', endingLength: -2.0,
    disableLoading: true, chartDebug: false, flidX: false, chartRatio: 1,
    bufferSize: 256, fps: 60, hardwareAccel: true, videoCodec: 'h264',
    encoder: 'auto', bitrateControl: 'CRF', bitrate: '28', targetAudio: 48000,
    video: false, audioBit: undefined, audioFormat: 'flac', background: false,
    aggressive: false, challengeColor: 'golden', challengeRank: 45,
    disableEffect: false, doubleHint: true, fxaa: false, noteScale: 1,
    particle: true, playerAvatar: null, playerName: '', playerRks: 15,
    sampleCount: 4, resPackPath: null, speed: 1, volumeMusic: 1, volumeSfx: 1,
    combo: 'AUTOPLAY', watermark: '', handSplit: false, noteSpeedFactor: 1.0,
    ffmpegThread: false, showProgressText: false, showTimeText: false,
    uiLine: true, uiScore: true, uiCombo: true, uiLevel: true, uiName: true,
    uiPb: true, uiPause: true, bar: false, scoreAim: false
  });
}

function saveDefaultConfig(config: RenderConfig) {
  const normalized = normalizeRenderConfig(config);
  defaultConfig.value = normalized;
  localStorage.setItem('defaultRenderConfig', JSON.stringify(normalized));
  toast(t('config-saved'), 'success');
}

// Declared after the helpers it uses so normalizeRenderConfig()'s VULKAN_CODEC
// is initialized before the saved config is read.
const defaultConfig = ref<RenderConfig>(loadDefaultConfig());

async function getPresets() {
  try {
    const m = (await invoke('get_presets')) as Record<string, any>;
    presets.value = [{ name: 'default' }, ...Object.keys(m).map((name) => ({ name }))];
    selectedPreset.value = presets.value[0].name;
  } catch { /* empty */ }
}

async function processNewPaths(paths: string[]) {
  const unique = [...new Set(paths)];
  const existing = new Set(charts.value.map((c) => c.path));
  const fresh = unique.filter((p) => !existing.has(p));
  if (!fresh.length) { toast(t('no-charts-found'), 'warning'); return; }
  for (const p of fresh) await addChart(p);
  toast(t('charts-added', { count: fresh.length }), 'success');
}

async function addFiles() {
  if (isAddingFiles.value) return;
  isAddingFiles.value = true;
  try {
    const files = await open({ multiple: true, filters: [{ name: t('chart-file'), extensions: ['zip', 'json', 'pez'] }] });
    if (!files) return;
    const paths = (Array.isArray(files) ? files : [files]).map((f) => typeof f === 'string' ? f : (f as any).path);
    await processNewPaths(paths);
  } catch { toast(t('add-files-failed'), 'error'); }
  finally { isAddingFiles.value = false; }
}

async function addFolder() {
  if (isAddingFolder.value) return;
  isAddingFolder.value = true;
  try {
    const folder = await open({ directory: true });
    if (!folder) return;
    const folderPath = typeof folder === 'string' ? folder : (folder as any).path;
    const files = (await invoke('list_chart_files', { path: folderPath })) as string[];
    if (!files?.length) return toast(t('no-charts-found'), 'warning');
    const valid = files.filter((f) => ['.json', '.zip', '.pez'].includes(f.toLowerCase().slice(f.lastIndexOf('.'))));
    await processNewPaths(valid);
  } catch { toast(t('add-folder-failed'), 'error'); }
  finally { isAddingFolder.value = false; }
}

/**
 * Illustrations are staged through the same backend command `RenderView`/`TasksView` use:
 * the file is extracted from the archive into the app cache, and that plain path is what
 * `convertFileSrc` can serve to the webview.
 *
 * They live in their own map rather than on the chart record: that keeps a few thousand
 * cache URLs out of the persisted JSON and out of the deep watcher, and — because only
 * the rows on screen ever ask for one — opening a 2000-chart library no longer fires 2000
 * IPC calls, 2000 cache writes and 2000 image decodes for cards nobody is looking at.
 */
const covers = reactive(new Map<string, string>());
const coverInflight = new Set<string>();
const coverQueue: string[] = [];
const COVER_CONCURRENCY = 3;
let coverBusy = 0;

const chartsById = computed(() => new Map(charts.value.map((c) => [c.id, c])));

function pumpCovers() {
  while (coverBusy < COVER_CONCURRENCY && coverQueue.length) {
    const id = coverQueue.shift()!;
    const chart = chartsById.value.get(id);
    if (!chart?.chartInfo?.illustration) { coverInflight.delete(id); continue; }
    coverBusy++;
    coverInflight.add(id);
    invoke<string>('load_chart_illustration', { path: chart.path, illustration: chart.chartInfo.illustration })
      .then((path) => { if (!covers.has(id)) covers.set(id, convertFileSrc(path)); })
      .catch((e) => console.error('Failed to load chart illustration:', e))
      .finally(() => {
        coverBusy--;
        coverInflight.delete(id);
        pumpCovers();
      });
  }
}

/** Queue only what is on (or just off) screen; a fast scroll discards the rest. */
function queueCovers(list: BatchChart[]) {
  coverQueue.length = 0;
  for (const chart of list) {
    if (!chart.chartInfo?.illustration) continue;
    if (covers.has(chart.id) || coverInflight.has(chart.id)) continue;
    coverQueue.push(chart.id);
  }
  pumpCovers();
}

async function addChart(path: string) {
  if (charts.value.some((c) => c.path === path)) return;
  const placeholder: BatchChart = { id: generateId(), path, name: t('adding-charts'), level: '...', charter: '...', status: 'pending', selected: true };
  const idx = charts.value.push(placeholder) - 1;
  try {
    const info = (await invoke('parse_chart', { path })) as ChartInfo;
    let aW = String(info.aspectRatio), aH = '1.0';
    for (const asp of [[16, 9], [4, 3], [8, 5], [3, 2]]) {
      if (Math.abs(asp[0] / asp[1] - info.aspectRatio) < 1e-4) { aW = String(asp[0]); aH = String(asp[1]); break; }
    }
    charts.value[idx] = { ...placeholder, name: info.name, level: info.level, charter: info.charter, chartInfo: info, aspectWidth: aW, aspectHeight: aH };
  } catch (e: any) {
    let msg = t('invalid-chart-file');
    if (e.message?.includes('as zip archive')) msg = t('file-type-error', { message: 'Not a ZIP archive' });
    else if (e.message?.includes('central directory')) msg = t('file-type-error', { message: 'Invalid ZIP format' });
    charts.value[idx] = { ...placeholder, name: t('failed'), status: 'failed', selected: false, error: msg };
  }
}

/* `window.confirm` is not synchronous in the webview: it returns before the sheet is
   answered, so the list was already gone by the time the question appeared. These
   actions ask first, then act. */
const confirmOpen = ref(false);
const confirmMessage = ref('');
let confirmResolve: ((ok: boolean) => void) | null = null;

function askConfirm(message: string) {
  confirmMessage.value = message;
  confirmOpen.value = true;
  return new Promise<boolean>((resolve) => { confirmResolve = resolve; });
}

function settleConfirm(ok: boolean) {
  confirmOpen.value = false;
  confirmResolve?.(ok);
  confirmResolve = null;
}

/** The footer of the selection bar acts on the selection, or on everything when the
    selection is empty or complete. */
const partialSelection = computed(() => selectedCount.value > 0 && selectedCount.value < charts.value.length);

async function clearList() {
  if (!charts.value.length) return;
  if (!(await askConfirm(t('clear-list') + '?'))) return;
  charts.value = [];
  covers.clear();
}

async function removeSelected() {
  const count = selectedCount.value;
  if (!count) return;
  if (!(await askConfirm(t('delete-selected-confirm', { count })))) return;
  charts.value = charts.value.filter((c) => !c.selected);
}

async function removeSelectedOrAll() {
  if (partialSelection.value) await removeSelected();
  else await clearList();
}
function clearDone() { charts.value = charts.value.filter((c) => c.status !== 'done'); }
function retryFailed() { charts.value.forEach((c) => { if (c.status === 'failed') c.status = 'pending'; }); }
function removeChart(id: string) {
  charts.value = charts.value.filter((c) => c.id !== id);
  if (menuCardId.value === id) menuCardId.value = null;
}

async function buildRenderParams() {
  if (!(await invoke('test_ffmpeg'))) throw new Error(t('ffmpeg-not-found'));
  let cfg = selectedPreset.value === 'default' ? defaultConfig.value : ((await invoke('get_presets')) as any)[selectedPreset.value];
  if (!cfg) cfg = defaultConfig.value;
  if (!cfg.resolution) throw new Error('Resolution missing');
  return normalizeRenderConfig(cfg as RenderConfig);
}

async function saveConfig() {
  const cfg = await configViewRef.value?.buildConfig();
  if (cfg) { saveDefaultConfig(cfg); configDialog.value = false; }
}

async function startRender() {
  // A snapshot of the queue: finished entries are removed from the list as the run goes,
  // and mutating the array under a live iterator would skip the next entry.
  const queue = charts.value.filter((c) => c.selected && c.status === 'pending');
  if (!queue.length) return toast(t('no-charts-selected'), 'warning');
  try {
    const cfg = await buildRenderParams();
    isRenderingQueue.value = true;
    for (const chart of queue) {
      if (!isRenderingQueue.value) break;
      chart.status = 'rendering';
      renderProgress.value = 0;
      try {
        if (!chart.chartInfo) throw new Error(t('chart-info-missing'));
      await invoke('post_render', { params: { path: chart.path, info: chart.chartInfo, config: cfg }, outputPath: getOutputPathArg() });
        chart.status = 'done';
        // Rendered charts leave the queue: it is a to-do list, and the result lives in
        // the task list. The delay is just long enough for the tick to be seen.
        chart.selected = false;
        setTimeout(() => removeRendered(chart.id), 800);
      } catch (err: any) {
        chart.status = 'failed';
        chart.error = err.message || String(err);
        toastError(err);
      }
    }
    if (isRenderingQueue.value) toast(t('batch-completed', { count: queue.length }), 'success');
  } catch (err) { toastError(err); }
  finally {
    isRenderingQueue.value = false;
    renderMsg.value = '';
    renderProgress.value = 0;
  }
}

/** Drops a finished entry from the list (the render result itself is already recorded). */
function removeRendered(id: string) {
  const index = charts.value.findIndex((c) => c.id === id);
  if (index < 0) return;
  charts.value.splice(index, 1);
  covers.delete(id);
  if (editingChartId.value === id) closeEditDialog();
}

function stopRender() { isRenderingQueue.value = false; toast(t('batch-stopped'), 'info'); }

const filteredCharts = computed(() => {
  if (!searchQuery.value.trim()) return charts.value;
  const q = searchQuery.value.toLowerCase();
  return charts.value.filter((c) => c.name.toLowerCase().includes(q) || c.level.toLowerCase().includes(q) || c.charter.toLowerCase().includes(q));
});

/* ===== Row windowing =====
   Hundreds of cards is enough to make scrolling stutter, so the grid mounts only the rows
   around the viewport plus two rows of margin and reserves the rest of the height on a
   spacer. Cards are square, so a row is exactly one card tall. */
const CARD_MIN_WIDTH = 160;
const OVERSCAN_ROWS = 2;

const gridScrollRef = ref<HTMLElement>();
const gridWidth = ref(0);
const gridHeight = ref(0);
const gridScrollTop = ref(0);

/**
 * `repeat(auto-fill, minmax(160px, 1fr))` resolves to exactly this many columns, so the
 * windowing maths below and the CSS track have to agree on the 160px minimum.
 */
const gridColumns = computed(() => Math.max(1, Math.floor(gridWidth.value / CARD_MIN_WIDTH)));
const rowHeight = computed(() => (gridWidth.value ? gridWidth.value / gridColumns.value : 0));
const gridRows = computed(() => Math.ceil(filteredCharts.value.length / gridColumns.value));
const gridSpan = computed(() => gridRows.value * rowHeight.value);

const firstRow = computed(() =>
  rowHeight.value ? Math.max(0, Math.floor(gridScrollTop.value / rowHeight.value) - OVERSCAN_ROWS) : 0);
const lastRow = computed(() =>
  rowHeight.value
    ? Math.min(gridRows.value - 1, Math.ceil((gridScrollTop.value + gridHeight.value) / rowHeight.value) + OVERSCAN_ROWS)
    : gridRows.value - 1);

/** Always starts on a row boundary, so the window keeps the sheet's column alignment. */
const visibleCharts = computed(() => {
  if (!gridWidth.value) return filteredCharts.value;
  const start = firstRow.value * gridColumns.value;
  const end = (lastRow.value + 1) * gridColumns.value;
  return filteredCharts.value.slice(start, Math.min(end, filteredCharts.value.length));
});
const windowOffset = computed(() => firstRow.value * rowHeight.value);

/* The window is re-sliced only when a row boundary is crossed, so the scroll position is
   snapped to a row here: within a row the container's own scrolling moves the pixels, and
   nothing in Vue re-renders at all. */
let scrollFrame = 0;
function onGridScroll() {
  if (scrollFrame) return;
  scrollFrame = requestAnimationFrame(() => {
    scrollFrame = 0;
    const top = gridScrollRef.value?.scrollTop ?? 0;
    const snapped = rowHeight.value ? Math.floor(top / rowHeight.value) * rowHeight.value : top;
    if (snapped !== gridScrollTop.value) gridScrollTop.value = snapped;
  });
}

/* The scroller only enters the DOM once there is something to show, so it is watched
   rather than measured on mount. */
let gridObserver: ResizeObserver | undefined;
watch(gridScrollRef, (el) => {
  gridObserver?.disconnect();
  if (!el) return;
  const sync = () => {
    gridWidth.value = el.clientWidth;
    gridHeight.value = el.clientHeight;
  };
  sync();
  gridObserver = new ResizeObserver(sync);
  gridObserver.observe(el);
});
onUnmounted(() => {
  gridObserver?.disconnect();
  if (scrollFrame) cancelAnimationFrame(scrollFrame);
  if (progressFrame) cancelAnimationFrame(progressFrame);
});

/** A new search starts at the top rather than mid-list; adding or removing a chart keeps
    the current position, which is where the user is working. */
watch(searchQuery, () => {
  gridScrollRef.value?.scrollTo({ top: 0 });
  gridScrollTop.value = 0;
});

const hasFailed = computed(() => charts.value.some((c) => c.status === 'failed'));
const hasDone = computed(() => charts.value.some((c) => c.status === 'done'));

const selectedCount = computed(() => charts.value.filter((c) => c.selected).length);
const allSelected = computed(() => charts.value.length > 0 && selectedCount.value === charts.value.length);

function toggleSelectAll() {
  const target = !allSelected.value;
  charts.value.forEach((c) => { if (c.status !== 'rendering') c.selected = target; });
}

let disposed = false;
const unlistenFns: UnlistenFn[] = [];
function track(p: Promise<UnlistenFn>) { p.then((fn) => disposed ? fn() : unlistenFns.push(fn)).catch((e) => console.error('Failed to register listener:', e)); }

onUnmounted(() => {
  disposed = true;
  unlistenFns.forEach((fn) => fn());
  unlistenFns.length = 0;
  window.removeEventListener('pointerdown', onWindowPointerDown);
  window.removeEventListener('resize', measurePanel);
});

track(listen('render-msg', (msg) => { renderMsg.value = msg.payload as string; }));
/* The encoder emits progress far faster than the screen refreshes; keeping the newest
   payload and painting once per frame avoids re-rendering the cards on every event. */
let progressFrame = 0;
let pendingProgress: { progress: number; fps: number; estimate: number } | null = null;
track(listen('render-progress', (msg) => {
  pendingProgress = msg.payload as { progress: number; fps: number; estimate: number };
  if (progressFrame) return;
  progressFrame = requestAnimationFrame(() => {
    progressFrame = 0;
    if (!pendingProgress) return;
    renderMsg.value = `FPS: ${pendingProgress.fps} | ${t('eta')}: ${moment.duration(pendingProgress.estimate, 'seconds').humanize(true, { ss: 1 })}`;
    renderProgress.value = pendingProgress.progress * 100;
  });
}));

/**
 * Opening a card for editing: the panel is anchored on that card so it reads as the card
 * itself unfolding, rather than a window appearing from nowhere.
 */
let lastCardEl: HTMLElement | null = null;

async function openEditDialog(id: string, el?: HTMLElement | null) {
  const chart = charts.value.find((c) => c.id === id);
  if (!chart?.chartInfo) return toast(t('chart-info-missing'), 'error');
  const area = mainRef.value;
  if (area && el) {
    const a = area.getBoundingClientRect();
    const c = el.getBoundingClientRect();
    const x = ((c.left + c.width / 2 - a.left) / a.width) * 100;
    const y = ((c.top + c.height / 2 - a.top) / a.height) * 100;
    panelOrigin.value = `${x}% ${y}%`;
  } else {
    panelOrigin.value = '50% 50%';
  }
  lastCardEl = el ?? null;
  editingChartId.value = id;
  menuCardId.value = null;
  panelOpen.value = true;
  // The card that opened the panel is now underneath it, so focus has to follow the
  // content — otherwise keyboard focus sits on a hidden card.
  await nextTick();
  measurePanel();
  panelRef.value?.focus({ preventScroll: true });
}

/* `editingChartId` survives the leave transition — the panel keeps rendering its fields
   while it shrinks away, so the id is only dropped once the animation is done. */
function closeEditDialog() { panelOpen.value = false; }
function onPanelClosed() {
  editingChartId.value = null;
  lastCardEl?.focus({ preventScroll: true });
  lastCardEl = null;
}

async function saveChartInfo() {
  if (!editingChartId.value) return;
  const chart = charts.value.find((c) => c.id === editingChartId.value);
  if (!chart?.chartInfo) return;
  const missing = (['name', 'level', 'charter'] as const).find((key) => !chart.chartInfo![key].trim());
  if (missing) {
    previewRef.value?.focusField(missing);
    toast(t('field-required'), 'error');
    return;
  }
  const asp = tryParseAspect(chart.aspectWidth, chart.aspectHeight);
  if (asp && chart.chartInfo) chart.chartInfo.aspectRatio = asp;
  // Collapsed cards read their label from the list item, not from `chartInfo`, so an
  // edited name/level/charter has to be mirrored or the grid would keep the old text.
  if (chart.chartInfo) {
    chart.name = chart.chartInfo.name;
    chart.level = chart.chartInfo.level;
    chart.charter = chart.chartInfo.charter;
  }
  closeEditDialog();
}

/* ===== Card gestures =====
   A left press either opens the card (release without movement) or paints a selection
   across every card it passes over. Right-click reveals that card's delete affordance.
   Both live on the card rather than in a menu, so the grid stays one flat surface. */
const DRAG_THRESHOLD = 6;
let press: { id: string; x: number; y: number; el: HTMLElement } | null = null;
let pressMoved = false;
/* Card currently under the pointer during a sweep; each *entry* toggles that card, so
   dragging back over one that was just selected takes the selection off again. */
let sweepCardId: string | null = null;

function onCardPointerDown(e: PointerEvent, chart: BatchChart) {
  if (e.button !== 0) return;
  const target = e.target as HTMLElement | null;
  if (target?.closest('.card-check') || target?.closest('mdui-button-icon')) return;
  press = { id: chart.id, x: e.clientX, y: e.clientY, el: e.currentTarget as HTMLElement };
  pressMoved = false;
  sweepCardId = null;
  window.addEventListener('pointermove', onCardPointerMove);
  window.addEventListener('pointerup', onCardPointerUp, { once: true });
  window.addEventListener('pointercancel', onCardPointerCancel, { once: true });
}

function onCardPointerMove(e: PointerEvent) {
  if (!press) return;
  if (!pressMoved && Math.hypot(e.clientX - press.x, e.clientY - press.y) < DRAG_THRESHOLD) return;
  if (!pressMoved) {
    // The sweep includes the card it started on; a click (no movement) still opens it.
    pressMoved = true;
    dragSelecting.value = true;
    const startId = press.id;
    sweepCardId = startId;
    const start = charts.value.find((c) => c.id === startId);
    if (start && start.status !== 'rendering') start.selected = !start.selected;
  }
  const target = document.elementFromPoint(e.clientX, e.clientY) as HTMLElement | null;
  const id = target?.closest<HTMLElement>('[data-card-id]')?.dataset.cardId;
  if (!id || id === sweepCardId) return;
  sweepCardId = id;
  const chart = charts.value.find((c) => c.id === id);
  if (chart && chart.status !== 'rendering') chart.selected = !chart.selected;
}

function endPress() {
  window.removeEventListener('pointermove', onCardPointerMove);
  window.removeEventListener('pointerup', onCardPointerUp);
  const current = press;
  const dragged = pressMoved;
  press = null;
  pressMoved = false;
  sweepCardId = null;
  dragSelecting.value = false;
  return { current, dragged };
}

function onCardPointerUp() {
  const { current, dragged } = endPress();
  if (!current || dragged) return;
  openEditDialog(current.id, current.el);
}

function onCardPointerCancel() { endPress(); }

function onCardContextMenu(chart: BatchChart) { menuCardId.value = chart.id; }

function onWindowPointerDown(e: PointerEvent) {
  if (!menuCardId.value) return;
  const target = e.target as HTMLElement | null;
  if (!target?.closest('.card-delete')) menuCardId.value = null;
}

function openBulkEditDialog() {
  bulkEditData.value = { aspectWidth: '', aspectHeight: '', backgroundDim: null, holdCover: null };
  bulkEditDialog.value = true;
}

function saveBulkEdit() {
  const asp = tryParseAspect(bulkEditData.value.aspectWidth, bulkEditData.value.aspectHeight);
  charts.value.filter((c) => c.selected && c.chartInfo).forEach((chart) => {
    if (!chart.chartInfo) return;
    if (asp) { chart.aspectWidth = bulkEditData.value.aspectWidth; chart.aspectHeight = bulkEditData.value.aspectHeight; chart.chartInfo.aspectRatio = asp; }
    if (bulkEditData.value.backgroundDim !== null) chart.chartInfo.backgroundDim = bulkEditData.value.backgroundDim;
    if (typeof bulkEditData.value.holdCover === 'boolean') chart.chartInfo.holdPartialCover = bulkEditData.value.holdCover;
  });
  bulkEditDialog.value = false;
  toast(t('config-saved'), 'success');
}

function tryParseAspect(w?: string, h?: string) {
  if (!w || !h) return undefined;
  const nW = parseFloat(w), nH = parseFloat(h);
  return isNaN(nW) || isNaN(nH) ? undefined : nW / nH;
}

const STORAGE_KEY = 'batch_render_charts_v2';
onMounted(() => {
  getPresets();
  const saved = localStorage.getItem(STORAGE_KEY);
  if (saved) {
    try {
      charts.value = JSON.parse(saved).map((c: any) => ({
        ...c,
        status: c.status === 'rendering' ? 'failed' : c.status,
      }));
    } catch { /* empty */ }
  }
  window.addEventListener('pointerdown', onWindowPointerDown);
  window.addEventListener('resize', measurePanel);
  setTimeout(() => { persistReady = true; }, 0);
});

/* A deep watch fires on every selection tick, and serialising a few thousand charts is
   milliseconds of main-thread work each time — so writes are coalesced into one per quiet
   moment instead. */
let persistTimer: ReturnType<typeof setTimeout> | undefined;
/* The restore itself trips the watcher; writing back what was just read would serialise
   a few thousand charts for nothing on every launch. */
let persistReady = false;
watch(charts, () => {
  if (!persistReady || persistTimer) return;
  persistTimer = setTimeout(() => {
    persistTimer = undefined;
    try { localStorage.setItem(STORAGE_KEY, JSON.stringify(charts.value)); } catch { /* empty */ }
  }, 600);
}, { deep: true });
onUnmounted(() => { if (persistTimer) clearTimeout(persistTimer); });

/* Only the rows in the window ask for an illustration. */
watch(visibleCharts, (list) => queueCovers(list), { immediate: true });

/* The panel is a fixed pixel size derived from the card, so it has to be recomputed when
   either side of that calculation moves. */
watch(() => [panelOpen.value, editingChart.value?.aspectWidth, editingChart.value?.aspectHeight], () => {
  if (panelOpen.value) nextTick(measurePanel);
});

function onHoldCoverChange(e: Event) {
  const v = (e.target as HTMLElement & { value?: string }).value;
  if (v !== 'keep' && v !== 'on' && v !== 'off') return;
  const next = v === 'keep' ? null : v === 'on';
  // The segmented group also emits change for programmatic value updates.
  if (next === bulkEditData.value.holdCover) return;
  bulkEditData.value.holdCover = next;
}
</script>

<template>
  <div class="batch-layout">
    <!-- Everything the detail view has to cover: the selection bar and the grid. The
         footer stays outside so the render action keeps its place under the panel. -->
    <div ref="mainRef" class="batch-main">
    <!-- Selection bar -->
    <div class="selection-bar">
      <div class="sel-left">
        <MdCheckbox
          :model-value="allSelected"
          :label="t('select-all')"
          @update:model-value="toggleSelectAll" />
        <span class="sel-count">{{ t('selected', { count: selectedCount }) }} / {{ t('total-charts', { count: charts.length }) }}</span>
        <mdui-button v-if="selectedCount > 1" variant="text" @click="openBulkEditDialog">
          <mdui-icon-edit-note slot="icon"></mdui-icon-edit-note>
          {{ t('bulk-edit') }}
        </mdui-button>
      </div>
      <div class="sel-right">
        <mdui-button v-if="hasFailed" variant="text" @click="retryFailed">
          <mdui-icon-refresh slot="icon"></mdui-icon-refresh>
          {{ t('retry-failed') }}
        </mdui-button>
        <mdui-button v-if="hasDone" variant="text" @click="clearDone">
          <mdui-icon-done-all slot="icon"></mdui-icon-done-all>
          {{ t('clear-done') }}
        </mdui-button>
        <mdui-button v-if="selectedCount" variant="text" @click="removeSelectedOrAll">
          <mdui-icon-delete--outlined slot="icon"></mdui-icon-delete--outlined>
          {{ partialSelection ? t('delete-selected', { count: selectedCount }) : t('clear-list') }}
        </mdui-button>
      </div>
    </div>

    <!-- Chart grid. The render action floats in its bottom-right corner, right where the
         pointer already rests after sweeping the grid. -->
    <div class="chart-list">
      <div v-if="!charts.length" class="empty-state">
        <mdui-icon-inbox--outlined class="empty-icon"></mdui-icon-inbox--outlined>
        <p class="md3-body">{{ t('no-charts') }}</p>
      </div>
      <div v-else-if="!filteredCharts.length" class="empty-state">
        <mdui-icon-search class="empty-icon"></mdui-icon-search>
        <p class="md3-body">{{ t('no-results') }}</p>
      </div>

      <div
        v-else
        ref="gridScrollRef"
        class="chart-grid"
        :class="{ 'is-drag-selecting': dragSelecting }"
        @scroll.passive="onGridScroll">
        <div class="grid-canvas" :style="{ height: `${gridSpan}px` }">
        <div class="grid-window" :style="{ transform: `translateY(${windowOffset}px)` }">
        <article
          v-for="item in visibleCharts"
          :key="item.id"
          class="chart-card"
          :class="{
            'is-selected': item.selected,
            'is-rendering': item.status === 'rendering',
            'is-failed': item.status === 'failed',
          }"
          :data-card-id="item.id"
          role="button"
          tabindex="0"
          :aria-label="item.name"
          @pointerdown="onCardPointerDown($event, item)"
          @contextmenu.prevent="onCardContextMenu(item)"
          @keydown.enter.prevent="openEditDialog(item.id)"
          @keydown.space.prevent="openEditDialog(item.id)">
          <!-- Unselected cards still show the illustration, cropped to the card's square. -->
          <div class="card-media">
            <img
              v-if="covers.get(item.id)"
              class="card-image"
              :src="covers.get(item.id)"
              alt=""
              draggable="false"
              loading="lazy"
              decoding="async" />
            <mdui-icon-image v-else class="card-media-icon" aria-hidden="true"></mdui-icon-image>
          </div>
          <span class="card-veil"></span>

          <span class="card-check" @pointerdown.stop @click.stop>
            <MdCheckbox
              v-model="item.selected"
              :disabled="item.status === 'rendering'"
              :label="t('select-item', { name: item.name })" />
          </span>

          <mdui-button-icon
            v-if="menuCardId === item.id"
            class="card-delete"
            :disabled="item.status === 'rendering'"
            :title="t('delete')"
            @pointerdown.stop
            @click.stop="removeChart(item.id)">
            <mdui-icon-delete--outlined aria-hidden="true"></mdui-icon-delete--outlined>
            <span class="md-sr-only">{{ t('delete') }}</span>
          </mdui-button-icon>

          <span class="card-caption">
            <span class="card-name" :title="item.name">{{ item.name }}</span>
            <span class="card-meta">
              {{ item.level }}
              <template v-if="item.status === 'rendering'"> · {{ Math.round(renderProgress) }}%</template>
              <template v-else-if="item.status === 'failed'"> · {{ t('failed') }}</template>
              <template v-else-if="item.status === 'done'"> · {{ t('done') }}</template>
            </span>
          </span>

          <span v-if="item.status === 'rendering'" class="card-progress" :style="{ width: `${renderProgress}%` }"></span>
        </article>
        </div>
        </div>
      </div>

    </div>

      <!-- The page behind the detail view is covered rather than glimpsed: the panel is a
           card-sized window on a plain surface, so no strip of grid peeks past its edges. -->
      <Transition name="chart-backdrop">
        <div
          v-if="panelOpen && editingChart?.chartInfo"
          class="chart-backdrop"
          @click="closeEditDialog"></div>
      </Transition>

      <!-- A card opened: it unfolds over the grid instead of opening a dialog. -->
      <Transition name="chart-panel" @after-leave="onPanelClosed">
        <section
          v-if="panelOpen && editingChart?.chartInfo"
          ref="panelRef"
          class="chart-panel"
          tabindex="-1"
          :style="{
            transformOrigin: panelOrigin,
            width: panelBox ? `${panelBox.width}px` : undefined,
            height: panelBox ? `${panelBox.height}px` : undefined,
          }"
          role="region"
          :aria-label="t('chart-info')">
          <header class="panel-bar">
            <mdui-button-icon @click="closeEditDialog">
              <mdui-icon-close aria-hidden="true"></mdui-icon-close>
              <span class="md-sr-only">{{ t('close') }}</span>
            </mdui-button-icon>
            <span class="panel-title">{{ t('chart-info') }}</span>
            <span class="toolbar-spacer"></span>
          </header>

          <div class="panel-body">
            <!-- Same scene the render flow shows, so the batch panel previews the video's
                 intro rather than a bare image. Text runs are editable in place. -->
            <div class="panel-preview">
              <ChartLoadingPreview
                ref="previewRef"
                :chart-info="editingChart.chartInfo"
                :cover-url="covers.get(editingChart.id) ?? null"
                :aspect="tryParseAspect(editingChart.aspectWidth, editingChart.aspectHeight)" />
            </div>

            <div class="panel-controls">
              <div class="aspect-row">
                <MdTextField v-model="editingChart.aspectWidth" variant="outlined" inputmode="decimal" :label="t('width')" />
                <span class="aspect-sep">:</span>
                <MdTextField v-model="editingChart.aspectHeight" variant="outlined" inputmode="decimal" :label="t('height')" />
              </div>
              <div class="slider-block">
                <div class="slider-header">
                  <span>{{ t('dim') }}</span>
                  <span class="slider-val">{{ Math.round(editingChart.chartInfo.backgroundDim * 100) }}%</span>
                </div>
                <MdSlider v-model="editingChart.chartInfo.backgroundDim" :min="0" :max="1" :step="0.01" :label="t('dim')" />
              </div>
              <div class="field-toggle">
                <span class="field-label">{{ t('hold_cover') }}</span>
                <MdSwitch v-model="editingChart.chartInfo.holdPartialCover" :label="t('hold_cover')" />
              </div>

              <!-- Both actions sit at the foot of the controls, under the thumb that just
                   finished adjusting them. -->
              <div class="panel-actions">
                <mdui-button variant="tonal" @click="previewChart(editingChart.id)">
                  <mdui-icon-slideshow slot="icon"></mdui-icon-slideshow>
                  {{ t('demo') }}
                </mdui-button>
                <mdui-button variant="filled" @click="saveChartInfo">
                  <mdui-icon-save slot="icon"></mdui-icon-save>
                  {{ t('save') }}
                </mdui-button>
              </div>
            </div>
          </div>
        </section>
      </Transition>
    </div>

    <!-- Footer: search and the render action share one baseline and sit on the page,
         not on a card. -->
    <div class="batch-footer">
      <div class="search-wrap">
        <mdui-icon-search class="search-icon" aria-hidden="true"></mdui-icon-search>
        <input
          v-model="searchQuery"
          role="searchbox"
          :placeholder="t('search-placeholder')"
          :aria-label="t('search-placeholder')"
          class="search-input" />
      </div>

      <mdui-chip v-if="isRenderingQueue" variant="elevated" class="rendering-chip">
        <mdui-circular-progress slot="icon" class="spin-anim"></mdui-circular-progress>
        {{ t('rendering') }}
      </mdui-chip>
      <span v-if="isRenderingQueue && renderMsg" class="dock-status">{{ renderProgress.toFixed(0) }}% · {{ renderMsg }}</span>

      <!-- Split action: the label starts the queue, the caret holds the import and
           config actions, so the footer carries one control instead of four. -->
      <div class="render-split">
        <mdui-button
          class="split-main"
          :variant="isRenderingQueue ? 'tonal' : 'filled'"
          @click="isRenderingQueue ? stopRender() : startRender()">
          <span>{{ isRenderingQueue ? t('stop-render') : `${t('start-render')} (${selectedCount})` }}</span>
          <mdui-icon-stop v-if="isRenderingQueue" class="render-icon" aria-hidden="true"></mdui-icon-stop>
          <mdui-icon-play-arrow v-else class="render-icon" aria-hidden="true"></mdui-icon-play-arrow>
        </mdui-button>

        <mdui-dropdown
          placement="top-end"
          trigger="click"
          @open="actionsOpen = true"
          @close="actionsOpen = false">
          <mdui-button
            slot="trigger"
            class="split-caret"
            :variant="isRenderingQueue ? 'tonal' : 'filled'"
            :aria-label="t('more-actions')"
            :aria-expanded="actionsOpen ? 'true' : 'false'">
            <mdui-icon-arrow-drop-down class="caret-icon" :class="{ 'is-open': actionsOpen }" aria-hidden="true"></mdui-icon-arrow-drop-down>
          </mdui-button>
          <mdui-menu>
            <mdui-menu-item :disabled="isAddingFiles" @click="addFiles">
              <mdui-icon-note-add--outlined slot="icon"></mdui-icon-note-add--outlined>
              {{ t('add-files') }}
            </mdui-menu-item>
            <mdui-menu-item :disabled="isAddingFolder" @click="addFolder">
              <mdui-icon-create-new-folder--outlined slot="icon"></mdui-icon-create-new-folder--outlined>
              {{ t('add-folder') }}
            </mdui-menu-item>
            <mdui-menu-item @click="configDialog = true">
              <mdui-icon-settings--outlined slot="icon"></mdui-icon-settings--outlined>
              {{ t('configure') }}
            </mdui-menu-item>
          </mdui-menu>
        </mdui-dropdown>
      </div>
    </div>


    <!-- Destructive actions ask first, in the app's own dialog. -->
    <mdui-dialog
      :open="confirmOpen"
      role="alertdialog"
      aria-modal="true"
      :aria-label="confirmMessage"
      @close="settleConfirm(false)"
      class="confirm-dialog">
      <div class="confirm-body">
        <mdui-icon-error--outlined class="confirm-icon" aria-hidden="true"></mdui-icon-error--outlined>
        <span class="confirm-message">{{ confirmMessage }}</span>
      </div>
      <div class="confirm-actions">
        <mdui-button variant="text" @click="settleConfirm(false)">{{ t('cancel') }}</mdui-button>
        <mdui-button variant="filled" @click="settleConfirm(true)">{{ t('confirm') }}</mdui-button>
      </div>
    </mdui-dialog>

    <!-- Config Dialog -->
    <mdui-dialog
      :open="configDialog"
      fullscreen
      role="dialog"
      aria-modal="true"
      :aria-label="t('configure')"
      v-focus-trap="configDialog"
      @close="configDialog = false"
      class="config-dialog">
      <div class="dialog-toolbar">
        <mdui-button-icon @click="configDialog = false">
          <mdui-icon-close aria-hidden="true"></mdui-icon-close>
          <span class="md-sr-only">{{ t('close') }}</span>
        </mdui-button-icon>
        <span class="dialog-title">{{ t('configure') }}</span>
        <div class="toolbar-spacer"></div>
        <mdui-button variant="text" @click="saveConfig">
          <mdui-icon-save slot="icon"></mdui-icon-save>
          {{ t('save') }}
        </mdui-button>
      </div>
      <div class="config-dialog-body">
        <ConfigView ref="configViewRef" />
      </div>
    </mdui-dialog>

    <!-- Bulk Edit Dialog -->
    <mdui-dialog
      :open="bulkEditDialog"
      role="dialog"
      aria-modal="true"
      :aria-label="t('bulk-edit-title')"
      v-focus-trap="bulkEditDialog"
      @close="bulkEditDialog = false"
      class="bulk-edit-dialog">
      <div class="dialog-toolbar">
        <mdui-button-icon @click="bulkEditDialog = false">
          <mdui-icon-close aria-hidden="true"></mdui-icon-close>
          <span class="md-sr-only">{{ t('close') }}</span>
        </mdui-button-icon>
        <span class="dialog-title">{{ t('bulk-edit-title') }}</span>
        <div class="toolbar-spacer"></div>
        <mdui-button variant="text" @click="saveBulkEdit">
          <mdui-icon-save slot="icon"></mdui-icon-save>
          {{ t('save') }}
        </mdui-button>
      </div>
      <div class="dialog-body">
        <div class="bulk-hint">
          <mdui-icon-info--outlined class="hint-icon"></mdui-icon-info--outlined>
          <span>{{ t('bulk-edit-hint') }}</span>
        </div>
        <div class="form-grid">
          <div class="aspect-row">
            <MdTextField v-model="bulkEditData.aspectWidth" variant="outlined" inputmode="decimal" :label="t('width')" />
            <span class="aspect-sep">:</span>
            <MdTextField v-model="bulkEditData.aspectHeight" variant="outlined" inputmode="decimal" :label="t('height')" />
          </div>
          <div class="slider-block">
            <div class="slider-header">
              <span>{{ t('dim') }}</span>
              <span class="slider-val">{{ bulkEditData.backgroundDim !== null ? Math.round(bulkEditData.backgroundDim * 100) + '%' : '—' }}</span>
            </div>
            <MdSlider
              :model-value="bulkEditData.backgroundDim ?? 0"
              @update:model-value="(v: number) => bulkEditData.backgroundDim = v"
              :min="0" :max="1" :step="0.01"
              :label="t('dim')" />
          </div>
          <div class="field-toggle">
            <span class="field-label" id="bulk-hold-cover-label">{{ t('hold_cover') }}</span>
            <mdui-segmented-button-group
              selects="single"
              :value="holdCoverValue"
              role="group"
              aria-labelledby="bulk-hold-cover-label"
              @change="onHoldCoverChange">
              <mdui-segmented-button value="keep">{{ t('hold-keep') }}</mdui-segmented-button>
              <mdui-segmented-button value="on">{{ t('hold-on') }}</mdui-segmented-button>
              <mdui-segmented-button value="off">{{ t('hold-off') }}</mdui-segmented-button>
            </mdui-segmented-button-group>
          </div>
        </div>
      </div>
    </mdui-dialog>
  </div>
</template>

<style scoped lang="scss">
@use './styles/breakpoints' as bp;
@use './styles/motion' as mo;

.batch-main {
  position: relative;
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
}

.batch-layout {
  /* This screen reads as a contact sheet, so its corners are tighter than the stock
     MD3 tokens: pills become soft rectangles and surfaces lose the extra-large sweep.
     Overriding the tokens here also reaches into mdui's shadow roots. */
  --mdui-shape-corner-extra-small: 2px;
  --mdui-shape-corner-small: 4px;
  --mdui-shape-corner-medium: 6px;
  --mdui-shape-corner-large: 8px;
  --mdui-shape-corner-extra-large: 10px;
  --mdui-shape-corner-full: 8px;

  position: relative;
  display: flex;
  flex-direction: column;
  height: 100vh;
  width: 100%;
  padding: 20px;
  box-sizing: border-box;
}

/* ===== Footer: search + render action ===== */
.batch-footer {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-shrink: 0;
  padding: 8px 0 0;
}

.search-wrap {
  position: relative;
  flex: 1 1 auto;
  min-width: 160px;
  height: 44px;
}

.search-icon {
  position: absolute;
  left: 12px;
  top: 50%;
  transform: translateY(-50%);
  color: rgb(var(--mdui-color-on-surface-variant));
  pointer-events: none;
  font-size: 1.25rem;
}

/* An outline on the page, not a filled field: the footer carries no card, and the
   render button beside it is the only solid thing there. */
.search-input {
  width: 100%;
  height: 100%;
  padding: 0 12px 0 40px;
  background-color: transparent;
  border: 1px solid rgb(var(--mdui-color-outline-variant));
  border-radius: var(--mdui-shape-corner-full);
  color: rgb(var(--mdui-color-on-surface));
  font-size: var(--mdui-typescale-body-medium-size);
  font-family: inherit;
  transition: border-color var(--mdui-motion-duration-short4) var(--mdui-motion-easing-standard);
}
.search-input:focus-visible {
  outline: 2px solid rgb(var(--mdui-color-primary));
  outline-offset: 2px;
  border-color: rgb(var(--mdui-color-primary));
}
.search-input::placeholder {
  color: rgb(var(--mdui-color-on-surface-variant));
}

/* One pill split in two: the label runs the queue, the caret opens the import and
   config menu, so the footer holds a single control. */
.render-split {
  display: flex;
  align-items: stretch;
  height: 44px;
  border-radius: var(--mdui-shape-corner-full);
  overflow: hidden;
}

.render-split mdui-button {
  --shape-corner: 0;
  height: 100%;
}

.split-main { padding-inline: 20px; }

.split-caret {
  min-width: 44px;
  border-inline-start: 1px solid rgba(var(--mdui-color-on-surface), 0.24);
}

/* The caret flips to point at the menu it just opened. */
.caret-icon {
  transition: transform var(--app-motion-duration-spatial-fast)
    var(--app-motion-spring-spatial-default, var(--mdui-motion-easing-emphasized-decelerate));
}

.caret-icon.is-open {
  transform: rotate(180deg);
}

.render-icon {
  margin-inline-start: 8px;
  font-size: 1.125rem;
}

.dock-status {
  max-width: 220px;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  font-size: var(--mdui-typescale-label-medium-size);
  color: rgb(var(--mdui-color-on-surface-variant));
}

/* ===== Selection Bar ===== */
.selection-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  /* 4px matches the checkbox inset inside the first card, so the two line up. */
  padding: 4px;
  flex-shrink: 0;
}

.sel-left, .sel-right {
  display: flex;
  align-items: center;
  gap: 8px;
}

.sel-count {
  white-space: nowrap;
  font-size: var(--mdui-typescale-body-small-size);
  color: rgb(var(--mdui-color-on-surface-variant));
}

.dock-status {
  max-width: 220px;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  font-size: var(--mdui-typescale-label-medium-size);
  color: rgb(var(--mdui-color-on-surface-variant));
}

.rendering-chip {
  animation: pulse-glow 2s infinite;
}
@keyframes pulse-glow {
  0% { box-shadow: 0 0 0 0 rgba(var(--mdui-color-tertiary), 0.4); }
  70% { box-shadow: 0 0 0 8px rgba(var(--mdui-color-tertiary), 0); }
  100% { box-shadow: 0 0 0 0 rgba(var(--mdui-color-tertiary), 0); }
}

.spin-anim {
  width: 1rem;
  height: 1rem;
  animation: spin 1.5s linear infinite;
}
@keyframes spin { 100% { transform: rotate(360deg); } }

/* ===== Chart grid ===== */
.chart-list {
  flex: 1;
  min-height: 0;
  overflow: hidden;
  position: relative;
}

.chart-grid {
  height: 100%;
  overflow-y: auto;
  overflow-x: hidden;
  position: relative;
}

/* The scroll height of the whole sheet lives here; only the rows near the viewport are
   mounted, and they are shifted into place by `translateY`. */
.grid-canvas {
  position: relative;
  width: 100%;
}

.grid-window {
  position: absolute;
  inset: 0 0 auto;
  /* The window is moved every scroll frame; promoting it keeps that to a compositor
     transform instead of a repaint of the whole visible sheet. */
  will-change: transform;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
  /* Without an explicit track size the rows share the container's height, and a full
     library collapses into overlapping strips — the cards keep their own square height
     and overflow into the scroll area instead. */
  grid-auto-rows: min-content;
  /* Cards are a contiguous sheet: no gutters, no radii, no outlines. Separation is the
     image edge itself, which is how a contact sheet reads. */
  gap: 0;
}

/* Paint-select ignores text and keeps the crosshair, so the gesture reads as one motion
   rather than a series of accidental hovers. */
.chart-grid.is-drag-selecting {
  cursor: crosshair;
  user-select: none;
}

.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: 100%;
  gap: 16px;
}

.empty-icon {
  font-size: 4rem;
  color: rgb(var(--mdui-color-outline));
}

.chart-card {
  position: relative;
  aspect-ratio: 1;
  flex-shrink: 0;
  overflow: hidden;
  background-color: rgb(var(--mdui-color-surface-container-high));
  cursor: pointer;
  /* Paint-to-select sweeps across the cards, so nothing inside them may be dragged or
     selected as text. */
  user-select: none;
  /* The card paints its own subtree (artwork + caption + progress); containment keeps a
     status change from invalidating anything outside it. */
  contain: layout paint style;
}

/* Focus stays inside the tile: an offset ring would paint over the neighbouring card. */
.chart-card:focus-visible {
  outline: 2px solid rgb(var(--mdui-color-primary));
  outline-offset: -2px;
}

/* Status without a frame: a broken chart is muted, a rendering one carries the progress
   bar, and selection is stated by the checkbox alone. */
.chart-card.is-failed .card-media {
  filter: grayscale(0.7) brightness(0.72);
}

/* A resting card shows the illustration `cover`-cropped to its square; the untouched
   image belongs to the expanded panel. */
.card-media {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  @include mo.bouncy(transform);
}

/* Decoded off the main thread and only when the card is near the viewport. `pointer-events`
   is off so the picture can never become the target of a native image drag — that cancels
   the pointer stream and broke the sweep-select. */
.card-image {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
  pointer-events: none;
  -webkit-user-drag: none;
}

.chart-card:hover .card-media { transform: scale(1.04); }

.card-media-icon {
  font-size: 2rem;
  color: rgba(var(--mdui-color-on-surface-variant), 0.55);
}

/* Scrim sits under the caption only, so the picture above it stays untouched. */
.card-veil {
  position: absolute;
  inset: auto 0 0;
  height: 56%;
  pointer-events: none;
  background: linear-gradient(to top, rgba(0, 0, 0, 0.74), rgba(0, 0, 0, 0.34) 46%, transparent);
}

.card-check {
  position: absolute;
  top: 4px;
  inset-inline-start: 4px;
  display: inline-flex;
  /* Just the box: no surface behind it. White ink plus a shadow keeps the outline
     readable over a bright illustration. */
  --mdui-color-on-surface: 255, 255, 255;
  filter: drop-shadow(0 1px 1px rgba(0, 0, 0, 0.55));
}

/* Right-click affordance: bare white glyph over the artwork, fading in rather than
   popping. The touch target stays 40px even though nothing is drawn around it. */
.card-delete {
  position: absolute;
  top: 0;
  inset-inline-end: 0;
  --mdui-color-on-surface-variant: 255, 255, 255;
  filter: drop-shadow(0 1px 3px rgba(0, 0, 0, 0.8));
  animation: card-delete-in var(--app-motion-duration-effects-fast) var(--mdui-motion-easing-standard);
}

@keyframes card-delete-in {
  from { opacity: 0; transform: scale(0.82); }
  to { opacity: 1; transform: none; }
}

.card-caption {
  position: absolute;
  inset: auto 0 0;
  display: flex;
  flex-direction: column;
  gap: 1px;
  padding: 8px 10px;
  pointer-events: none;
  color: #fff;
}

.card-name {
  font-size: var(--mdui-typescale-title-small-size);
  font-weight: 500;
  line-height: 1.25;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.card-meta {
  font-size: var(--mdui-typescale-label-small-size);
  color: rgba(255, 255, 255, 0.72);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.card-progress {
  position: absolute;
  inset: auto auto 0 0;
  height: 3px;
  background-color: rgb(var(--mdui-color-tertiary));
  transition: width var(--app-motion-duration-effects-slow) var(--mdui-motion-easing-standard-decelerate);
}

/* ===== Expanded card ===== */
.chart-backdrop {
  position: absolute;
  inset: 0;
  z-index: 3;
  background-color: rgb(var(--mdui-color-surface));
}

.chart-backdrop-enter-active,
.chart-backdrop-leave-active {
  transition: opacity var(--app-motion-duration-effects-fast) var(--mdui-motion-easing-standard);
}

.chart-backdrop-enter-from,
.chart-backdrop-leave-to {
  opacity: 0;
}

.chart-panel {
  position: absolute;
  inset: 0;
  /* Card-sized and centred; the backdrop behind it is what hides the page. */
  margin: auto;
  z-index: 4;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  /* Square like the cards it grows out of, and no outline: the fill difference and the
     shadow are what separate it from the grid. */
  background-color: rgb(var(--mdui-color-surface-container));
  box-shadow: var(--mdui-elevation-level2);
}

.chart-panel:focus-visible {
  outline: 2px solid rgb(var(--mdui-color-primary));
  outline-offset: 2px;
}

/* Grows out of the card that was clicked — `transform-origin` is set per card — and
   collapses back toward it. Slow on the way out, because this is a whole surface
   taking over the grid; quick on the way back. */
.chart-panel-enter-active {
  transition:
    opacity var(--app-motion-duration-effects-fast) var(--mdui-motion-easing-standard),
    transform var(--app-motion-duration-spatial-slow) var(--app-motion-spring-spatial-default, var(--mdui-motion-easing-emphasized-decelerate));
}

.chart-panel-leave-active {
  transition:
    opacity var(--app-motion-duration-effects-fast) var(--mdui-motion-easing-standard),
    transform var(--app-motion-duration-spatial-fast) var(--mdui-motion-easing-standard-accelerate);
}

.chart-panel-enter-from { opacity: 0; transform: scale(0.16); }
.chart-panel-leave-to { opacity: 0; transform: scale(0.92); }

.panel-bar {
  display: flex;
  align-items: center;
  gap: 4px;
  flex-shrink: 0;
  height: 52px;
  padding: 0 12px 0 8px;
  border-bottom: 1px solid rgb(var(--mdui-color-outline-variant));
}

.panel-title {
  padding-inline-start: 4px;
  font-size: var(--mdui-typescale-title-medium-size);
  font-weight: var(--mdui-typescale-title-medium-weight);
  color: rgb(var(--mdui-color-on-surface));
}

.panel-body {
  flex: 1;
  min-height: 0;
  display: flex;
}

/* The scene is black-framed by its own artwork, so the area around it only needs to be
   dark enough not to compete with it. */
.panel-preview {
  position: relative;
  flex: 1;
  min-width: 0;
  min-height: 0;
  display: flex;
  /* No padding: the panel is the card's size, so the scene runs edge to edge. */
  padding: 0;
  background-color: rgb(var(--mdui-color-surface-container-lowest));
}

.panel-controls {
  flex: 0 0 300px;
  display: flex;
  flex-direction: column;
  gap: 20px;
  /* No right gutter: the action row below has to line up with the render button in the
     footer, which sits flush against the same page edge. The fields keep their own. */
  padding: 20px 0 16px 20px;
  overflow-y: auto;
}

.panel-controls > :not(.panel-actions) {
  margin-inline-end: 20px;
}

.panel-actions {
  display: flex;
  gap: 8px;
  margin-top: auto;
  padding-top: 8px;
}

.panel-actions mdui-button {
  flex: 1 1 0;
  min-width: 0;
}

/* ===== Dialogs ===== */
.config-dialog::part(panel) {
  padding: 0;
  border-radius: 0;
}

.config-dialog::part(body) {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.bulk-edit-dialog::part(panel) {
  max-width: min(600px, 90vw);
}

.dialog-toolbar {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 0 12px;
  flex-shrink: 0;
}

.config-dialog .dialog-toolbar {
  height: 64px;
  padding: 0 12px 0 8px;
  background-color: rgb(var(--mdui-color-surface));
  border-bottom: 1px solid rgb(var(--mdui-color-outline-variant));
}

.dialog-title {
  padding-inline-start: 4px;
  font-size: var(--mdui-typescale-title-large-size);
  font-weight: var(--mdui-typescale-title-large-weight);
  line-height: var(--mdui-typescale-title-large-line-height);
  color: rgb(var(--mdui-color-on-surface));
}

.toolbar-spacer {
  flex: 1;
}

.config-dialog-body {
  flex: 1;
  min-height: 0;
  overflow: hidden;
}

.dialog-body {
  padding: 20px;
  overflow-y: auto;
}

/* ===== Confirmation ===== */
.confirm-dialog::part(panel) {
  max-width: min(420px, 90vw);
}

.confirm-body {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  padding: 24px 24px 4px;
  color: rgb(var(--mdui-color-on-surface));
}

.confirm-icon {
  flex-shrink: 0;
  font-size: 1.5rem;
  color: rgb(var(--mdui-color-error));
}

.confirm-message {
  font-size: var(--mdui-typescale-body-medium-size);
  line-height: 1.5;
}

.confirm-actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
  padding: 12px 16px 16px;
}

/* ===== Form ===== */
.form-grid {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.aspect-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.aspect-sep {
  font-size: var(--mdui-typescale-title-large-size);
  color: rgb(var(--mdui-color-on-surface-variant));
}

.slider-block {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.slider-header {
  display: flex;
  justify-content: space-between;
  align-items: baseline;
  color: rgb(var(--mdui-color-on-surface-variant));
  font-size: var(--mdui-typescale-body-medium-size);
}

.slider-val {
  font-family: 'Roboto Mono', 'Consolas', monospace;
  font-size: var(--mdui-typescale-body-small-size);
  font-weight: var(--mdui-typescale-label-large-weight);
  color: rgb(var(--mdui-color-on-surface));
}

.field-toggle {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.field-label {
  font-size: var(--mdui-typescale-body-medium-size);
  color: rgb(var(--mdui-color-on-surface));
}

.bulk-hint {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 12px 16px;
  border-radius: var(--mdui-shape-corner-medium);
  background-color: rgb(var(--mdui-color-secondary-container));
  color: rgb(var(--mdui-color-on-secondary-container));
  font-size: var(--mdui-typescale-body-small-size);
  margin-bottom: 16px;
}

.hint-icon {
  font-size: 1.25rem;
  flex-shrink: 0;
}

/* ===== Responsive ===== */
@include bp.below-expanded {
  .batch-layout { padding: 12px; }
  .batch-footer { flex-wrap: wrap; }
  .search-wrap { flex: 1 1 100%; }

  /* Stacked, the scene takes the top band and the controls sit under it. */
  .panel-body { flex-direction: column; }
  .panel-preview { flex: 1 1 auto; padding: 0; }
  .panel-controls {
    flex: 0 0 auto;
    flex-direction: row;
    flex-wrap: wrap;
    align-items: center;
    gap: 12px 20px;
    padding: 12px 16px;
  }

  .dock-status { display: none; }
}
</style>
