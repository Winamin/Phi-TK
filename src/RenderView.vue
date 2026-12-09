<i18n>
  en:
    already-running: Phi TK is already running

    prev-step: Previous
    next-step: Next
    steps:
      choose: 'Choose the chart'
      config: 'Configure chart'
      options: 'Render options'
      render: 'Render'

    choose:
      archive: Archive
      folder: Folder
      folder-desc: Unpacked chart folder
      filter-name: Chart file

    chart-file: Chart file
    choose-drop: Drag and drop chart file here
    parsing: Parsing chart…

    recent:
      title: Recent charts
      empty: Charts you open will show up here
      expand: Show all charts
      search: Search by name, charter or level…
      lost: This chart is gone
      remove: Remove from history
      prev: Previous chart
      next: Next chart
      open: Open this chart
      open-hint: Click the cover to open it
      no-match: No chart matches that search
    close: Close
    shortcuts:
      title: Keyboard shortcuts
      label: Shortcuts
      close: Close the current page
      next: Next step
      back: Previous step
      open: Open a chart
      help: Toggle this help
      hint: Shortcuts are disabled while typing in a field

    chart-name: Chart name
    charter: Charter
    composer: Composer
    illustrator: Illustrator
    level: Level
    aspect: Aspect ratio
    dim: Background dim
    hold_cover: Hold Head Partial Cover

    tip: Tip
    tip-placeholder: Leave empty to choose randomly
    loading-preview: Loading screen preview
    edit-hint: Enter to save · Esc to cancel
    illustration-failed: Failed to load the illustration

    preview: Preview
    render: Render
    play: Play

    render-started: Rendering has started!
    saving-to-gallery: Saving to the gallery…
    see-tasks: See tasks
    next-chart: Render Next Chart
    duration: Elapsed
    render-status: 'Progress: {progress}% | FPS: {fps} | ETA: {estimate}'

    ffmpeg-not-found: You haven't installed ffmpeg yet. Please download FFmpeg.exe and put it in the specific folder.

  zh-CN:
    already-running: Phi TK 已经在运行

    prev-step: 上一步
    next-step: 下一步
    steps:
      choose: '选择谱面'
      config: '配置谱面'
      options: '渲染参数'
      render: '渲染视频'

    choose:
      archive: 压缩包
      folder: 文件夹
      folder-desc: 已解压的谱面文件夹
      filter-name: 谱面文件

    chart-file: 谱面文件
    choose-drop: 拖拽谱面文件到此处
    parsing: 解析谱面中…

    recent:
      title: 历史打开谱面
      empty: 打开过的谱面会出现在这里
      expand: 展开历史谱面
      search: 搜索谱面、谱师或难度…
      lost: 该谱面已丢失
      remove: 从历史中删除
      prev: 上一个
      next: 下一个
      open: 打开此谱面
      open-hint: 点击封面即可加载
      no-match: 没有匹配的谱面
    close: 关闭
    shortcuts:
      title: 键盘快捷键
      label: 快捷键
      close: 关闭当前页面
      next: 下一步
      back: 上一步
      open: 打开谱面
      help: 显示 / 隐藏本帮助
      hint: 输入框聚焦时快捷键自动停用

    chart-name: 谱面名
    charter: 谱师
    composer: 曲师
    illustrator: 画师
    level: 难度
    aspect: 宽高比
    dim: 背景昏暗程度
    hold_cover: Hold 头部遮罩

    tip: Tip
    tip-placeholder: 留空则随机选择
    loading-preview: 加载界面预览
    edit-hint: Enter 保存 · Esc 取消
    illustration-failed: 曲绘加载失败

    preview: 演示
    render: 渲染
    play: 游玩

    render-started: 视频开始渲染了！
    saving-to-gallery: 正在保存到相册…
    see-tasks: 查看任务列表
    next-chart: 渲染下一个谱面
    duration: 耗时
    render-status: '进度：{progress}% | FPS: {fps} | 预计：{estimate}'

    ffmpeg-not-found: 笨蛋怎么没安装 FFmpeg。请下载 FFmpeg.exe 并放置在指定文件夹内。

  </i18n>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted, nextTick, reactive } from 'vue';
import { useRouter } from 'vue-router';
import { useI18n } from 'vue-i18n';
import { watch } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { getOutputPathArg } from './outputPath';
import { convertFileSrc } from '@tauri-apps/api/core';
import { toastError, toast, isString, validateFields } from './common';
import type { ChartInfo, FileDropEvent, Task } from './model';
import ConfigView from './components/ConfigView.vue';
import ChartLoadingPreview from './components/ChartLoadingPreview.vue';
import MdTextField from './components/md/MdTextField.vue';
import MdSlider from './components/md/MdSlider.vue';
import MdSwitch from './components/md/MdSwitch.vue';
import moment from 'moment';
import * as dialog from '@tauri-apps/plugin-dialog';
import { importChart, pickChartFiles } from './chart-files';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import gsap from 'gsap';
import { prefersReducedMotion } from './a11y';
const { t } = useI18n();

// Tauri's `listen` resolves asynchronously, so a component unmounted before it settles
// must still release the handle — hence the `disposed` guard.
let disposed = false;
const unlistenFns: UnlistenFn[] = [];

function track(pending: Promise<UnlistenFn>) {
  pending.then((unlisten) => (disposed ? unlisten() : unlistenFns.push(unlisten))).catch((e) => console.error('Failed to register listener:', e));
}

onUnmounted(() => {
  disposed = true;
  unlistenFns.forEach((unlisten) => unlisten());
  unlistenFns.length = 0;
});

/* Single-instance guard. It is desktop-only backend state, so a backend without
   the command (the Android one) must fall through rather than reject this setup:
   a rejection here leaves the Suspense fallback on screen forever and the first
   page never appears. */
try {
  if (!(await invoke<boolean>('is_the_only_instance'))) {
    await dialog.message(t('already-running'));
    await invoke('exit_program');
  }
} catch {
  /* No single-instance guard on this backend — one process per app. */
}

const router = useRouter();

const steps = ['choose', 'config', 'options', 'render'];
const stepIndex = ref(1),
  step = computed(() => steps[stepIndex.value - 1]);

const chartInfo = ref<ChartInfo>();
let chartPath = '';

const choosingChart = ref(false),
  parsingChart = ref(false);

const flipCardRef = ref<HTMLElement>();
const previewRef = ref<InstanceType<typeof ChartLoadingPreview> | null>(null);

async function chooseChart(folder?: boolean) {
  if (choosingChart.value) return;
  choosingChart.value = true;
  try {
    const picked = await pickChartFiles(!!folder, !folder);
    if (!picked.length) return;
    await loadChart(picked[0]);
  } catch (e) {
    toastError(e);
  } finally {
    choosingChart.value = false;
  }
}

async function loadChart(file: string) {
  try {
    parsingChart.value = true;
    /* `import_chart` resolves a picked URI to a real path (and copies it on Android);
       everything after this point — covers, render, history — needs that path. */
    const imported = await importChart(file);
    chartPath = imported.path;
    setRenderCover(null);
    clearChartIllustration();
    chartInfo.value = imported.info;
    loadChartIllustration(imported.path, chartInfo.value.illustration);
    rememberChart(chartInfo.value, imported.path);
    aspectWidth.value = String(chartInfo.value.aspectRatio);
    aspectHeight.value = '1.0';
    for (let asp of [
      [16, 9],
      [4, 3],
      [8, 5],
      [3, 2],
    ]) {
      if (Math.abs(asp[0] / asp[1] - chartInfo.value.aspectRatio) < 1e-4) {
        aspectWidth.value = String(asp[0]);
        aspectHeight.value = String(asp[1]);
        break;
      }
    }

    await nextTick();
    performFlip();
  } catch (e) {
    toastError(e);
  } finally {
    parsingChart.value = false;
  }
}

function performFlip() {
  stepIndex.value = 2;
  nextTick(() => {
    if (flipCardRef.value) {
      if (prefersReducedMotion()) return;
      gsap.from(flipCardRef.value, {
        scale: 0.96,
        opacity: 0,
        y: 24,
        duration: 0.45,
        ease: 'power2.out',
      });
    }
  });
}

function unflipCard() {
  stepIndex.value = 1;
}

const aspectWidth = ref('0'),
  aspectHeight = ref('0');

const form = ref<HTMLFormElement>();

const configView = ref<typeof ConfigView>();
async function buildParams() {
  let config = await configView.value!.buildConfig();
  if (!config) return null;
  const aspect = tryParseAspect();
  if (aspect !== undefined) {
    chartInfo.value!.aspectRatio = aspect;
  }
  return {
    path: chartPath,
    info: chartInfo.value,
    config,
  };
}

watch([aspectWidth, aspectHeight], () => {
  const aspect = tryParseAspect();
  if (aspect !== undefined && chartInfo.value) chartInfo.value.aspectRatio = aspect;
});

async function postRender() {
  try {
    let params = await buildParams();
    if (!params) return false;
    const outputPath = getOutputPathArg();
    await invoke('post_render', { params, outputPath });
    return true;
  } catch (e) {
    toastError(e);
    return false;
  }
}

async function previewChart() {
  try {
    let params = await buildParams();
    if (!params) return false;
    params.config.autoplay = true;
    await invoke('preview_chart', { params });
    return true;
  } catch (e) {
    toastError(e);
    return false;
  }
}

async function playChart() {
  try {
    let params = await buildParams();
    if (!params) return false;
    params.config.autoplay = false;
    await invoke('preview_chart', { params });
    return true;
  } catch (e) {
    toastError(e);
    return false;
  }
}

const renderMsg = ref(''),
  renderProgress = ref<number>(),
  renderDuration = ref<number>();
const renderCover = ref<string | null>(null);
/* Illustrations come back as bytes, so they are painted through blob URLs. Those have
   to be handed back explicitly; `renderCover` may also hold an `asset://` URL (a task's
   cover file), which is why the release below only touches `blob:`. */
const coverUrls = new Set<string>();

function releaseCover(url: string | null | undefined) {
  if (!url || !url.startsWith('blob:')) return;
  URL.revokeObjectURL(url);
  coverUrls.delete(url);
}

function setRenderCover(url: string | null) {
  if (renderCover.value !== url) releaseCover(renderCover.value);
  renderCover.value = url;
}

/** The backend returns the illustration's bytes; an object URL paints them. */
async function coverUrlFor(path: string, illustration: string) {
  const data = await invoke<ArrayBuffer | number[]>('load_chart_illustration', { path, illustration });
  const url = URL.createObjectURL(new Blob([new Uint8Array(data as ArrayBuffer)]));
  coverUrls.add(url);
  return url;
}
let coverPollInterval: ReturnType<typeof setInterval> | null = null;
track(listen('render-msg', (msg) => (renderMsg.value = msg.payload as string)));
track(
  listen('render-progress', (msg) => {
    let payload = msg.payload as { progress: number; fps: number; estimate: number };
    renderMsg.value = t('render-status', {
      progress: (payload.progress * 100).toFixed(2),
      fps: payload.fps,
      estimate: moment.duration(payload.estimate, 'seconds').humanize(true, { ss: 1 }),
    });
    renderProgress.value = payload.progress * 100;
  }),
);
// Deliberately does *not* advance `stepIndex`: 'render' is the last step, so incrementing
// left `step` undefined and blanked the whole view once the render finished. The elapsed
// time now lands on the render surface instead.
track(listen('render-done', (msg) => (renderDuration.value = Math.round(msg.payload as number))));

/* The backend's render events are desktop-only; on Android the task list is the only
   source of truth, so the same poll that picks up the cover also feeds progress,
   the status line and the final duration. Whichever of the two arrives first wins. */
async function pollRenderTask() {
  try {
    const tasks = await invoke<Task[]>('get_tasks');
    const task = tasks?.find((t) => t.path === chartPath);
    if (!task) return;

    if (task.cover && !renderCover.value) setRenderCover(convertFileSrc(task.cover));

    const status = task.status;
    if (status.type === 'rendering') {
      renderProgress.value = status.progress * 100;
      renderMsg.value = t('render-status', {
        progress: (status.progress * 100).toFixed(2),
        fps: status.encoder_fps || status.fps,
        estimate: moment.duration(status.estimate, 'seconds').humanize(true, { ss: 1 }),
      });
      return;
    }
    if (status.type === 'saving') {
      renderProgress.value = 100;
      renderMsg.value = t('saving-to-gallery');
      return;
    }
    if (status.type === 'done') {
      renderProgress.value = 100;
      renderDuration.value = Math.round(status.duration);
    }
    stopCoverPolling();
  } catch (e) {
    console.error('Failed to poll render task:', e);
  }
}

function startCoverPolling() {
  stopCoverPolling();
  pollRenderTask();
  coverPollInterval = setInterval(pollRenderTask, 700);
}

function stopCoverPolling() {
  if (coverPollInterval) {
    clearInterval(coverPollInterval);
    coverPollInterval = null;
  }
}

watch(step, (s) => {
  if (s === 'render') startCoverPolling();
  else stopCoverPolling();
});

onUnmounted(() => stopCoverPolling());

async function moveNext() {
  if (step.value === 'config') {
    const missing = (['name', 'level', 'charter'] as const).find((key) => !chartInfo.value?.[key].trim());
    if (missing) {
      previewRef.value?.focusField(missing);
      toast(t('has-error'), 'error');
      return;
    }
    if (tryParseAspect() !== undefined && validateFields(form.value)) {
      stepIndex.value++;
    } else {
      toast(t('has-error'), 'error');
    }
    return;
  }
  if (step.value === 'options') {
    if (await postRender()) {
      stepIndex.value++;
    }
    return;
  }
}

function goBack() {
  if (step.value === 'config') {
    unflipCard();
    return;
  }
  if (stepIndex.value > 1) {
    stepIndex.value--;
  }
}

/* ============================================================================
   Step chrome.

   Steps above `choose` are plain full-area pages, so `onStepPage` gates which
   of the two top-level branches renders — the launcher or a step page.
   ============================================================================ */

/** Whether a step page is showing (i.e. the launcher is unmounted). */
const onStepPage = computed(() => step.value !== 'choose');

/**
 * The config and render-options steps are dense forms that want the full window,
 * so the app rail folds away for them. The render-result step is read-only, and
 * the user is likely to head for "tasks" next — the rail comes back there.
 */
const wantsFullWidth = computed(() => step.value === 'config' || step.value === 'options');

function emitRail(hidden: boolean) {
  window.dispatchEvent(new CustomEvent('rail-hidden', { detail: hidden }));
}

watch(wantsFullWidth, emitRail, { immediate: true });
// A step flow can end by navigation rather than by the user stepping back, so the
// rail must be restored on the way out or it would stay hidden for the whole app.
onUnmounted(() => emitRail(false));

const surfaceTitle = computed(() => t(`steps.${step.value}`));

function closeSurfaces() {
  stepIndex.value = 1;
}

const showShortcuts = ref(false);

function onKeydown(e: KeyboardEvent) {
  // The preview's inline editor owns Enter/Esc/Tab while open, and every page-level
  // shortcut has to stand down behind it.
  if (previewRef.value?.isEditing) return;
  const target = e.target as HTMLElement | null;
  // Never hijack keys while the user is typing into a field.
  const typing = !!target && (target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.isContentEditable);

  if (e.key === 'Escape') {
    if (historyOpen.value) {
      closeHistory();
      return;
    }
    if (showShortcuts.value) {
      showShortcuts.value = false;
      return;
    }
    if (onStepPage.value && !typing) closeSurfaces();
    return;
  }

  if (!onStepPage.value && !historyOpen.value && !typing) {
    // The launcher owns the arrow keys while the carousel is up; a step page
    // takes them over for its own previous/next motion.
    if (e.key === 'ArrowLeft') moveDeck(-1);
    if (e.key === 'ArrowRight') moveDeck(1);
  }

  if (e.key === '?' && !typing) {
    showShortcuts.value = !showShortcuts.value;
    return;
  }

  if (e.ctrlKey && e.key === 'o') {
    e.preventDefault();
    closeSurfaces();
    chooseChart(e.shiftKey);
    return;
  }

  // Arrow-driven stepping mirrors a modal wizard: only active on floating layers.
  if (onStepPage.value && !typing) {
    if (e.key === 'ArrowRight' && step.value === 'config') moveNext();
    if (e.key === 'ArrowLeft') goBack();
  }
}

onMounted(() => window.addEventListener('keydown', onKeydown));
onUnmounted(() => window.removeEventListener('keydown', onKeydown));

let chartInQuery = router.currentRoute.value.query.chart;
if (isString(chartInQuery)) {
  onMounted(() => loadChart(chartInQuery as string));
}

function tryParseAspect(): number | undefined {
  const width = Number(aspectWidth.value),
    height = Number(aspectHeight.value);
  if (!Number.isFinite(width) || !Number.isFinite(height) || width <= 0 || height <= 0) return undefined;
  const aspect = width / height;
  return Number.isFinite(aspect) && aspect > 0 ? aspect : undefined;
}

const illustrationLoading = ref(false);
let illustrationRequest = 0;

function clearChartIllustration() {
  illustrationRequest++;
  illustrationLoading.value = false;
}

async function loadChartIllustration(path: string, illustration?: string) {
  if (!illustration) return;
  const request = illustrationRequest;
  illustrationLoading.value = true;
  try {
    const cover = await coverUrlFor(path, illustration);
    if (disposed || request !== illustrationRequest) {
      releaseCover(cover);
      return;
    }
    setRenderCover(cover);
  } catch (e) {
    if (!disposed && request === illustrationRequest) {
      console.error('Failed to load chart illustration:', e);
      toast(t('illustration-failed'), 'error');
    }
  } finally {
    if (request === illustrationRequest) illustrationLoading.value = false;
  }
}

onUnmounted(() => {
  clearChartIllustration();
  for (const url of [...coverUrls]) releaseCover(url);
});

/** The dim slider stores 0–1 but reads better as a percentage on the handle label. */
const dimLabel = (value: number) => `${Math.round(value * 100)}%`;

const durationText = computed(() => (renderDuration.value === undefined ? '' : moment.duration(renderDuration.value, 'seconds').humanize()));

const fileHovering = ref(false);
track(listen('tauri://drag-over', () => (fileHovering.value = step.value === 'choose')));
track(listen('tauri://drag-leave', () => (fileHovering.value = false)));
track(
  listen('tauri://drag-drop', async (payload) => {
    const files = (payload.payload as FileDropEvent).paths;
    fileHovering.value = false;
    // A drop anywhere returns to the launcher and loads the new chart, so the
    // wizard never keeps stale options from the previous chart on screen.
    stepIndex.value = 1;
    await loadChart(files[0]);
  }),
);

function resetAndGoChoose() {
  stepIndex.value = 1;
  chartInfo.value = undefined;
  chartPath = '';
  setRenderCover(null);
  clearChartIllustration();
}

/* ============================================================================
   Start screen — history.

   The launcher is one centred carousel of previously opened charts plus the two
   "open" actions. The carousel is a film strip: every slide is absolutely
   positioned at the container's centre and shifted by its own distance from the
   current index, so moving one step costs one class change and the browser
   animates the rest. No measurements, no scroll listeners.

   Everything here is read-only chrome around the two "open" actions, so each
   accessor is defensive: a missing `localStorage` key or a corrupt stored blob
   must degrade to a placeholder rather than break the landing surface.
   ============================================================================ */

type RecentChart = {
  path: string;
  name: string;
  level?: string;
  charter?: string;
  /** Illustration path inside the chart, kept so a cover can be loaded without
   *  re-parsing the whole chart on every launch. */
  illustration?: string;
  at: number;
};

const RECENT_KEY = 'recentCharts';
/** The history doubles as the "all charts" sheet behind the expand button, so it
 *  keeps far more entries than the carousel ever shows at once. */
const RECENT_LIMIT = 40;

const recentCharts = ref<RecentChart[]>([]);

/** Cover images, keyed by chart path, as `asset://` URLs ready for `<img>`. */
const covers = reactive(new Map<string, string>());
const coverInflight = new Set<string>();

/** Paths whose chart file (or folder) is gone; painted grey and not openable. */
const lostCharts = reactive(new Set<string>());

function readRecent(): RecentChart[] {
  try {
    const raw = localStorage.getItem(RECENT_KEY);
    if (!raw) return [];
    const parsed = JSON.parse(raw) as unknown;
    if (!Array.isArray(parsed)) return [];
    return parsed.filter((x): x is RecentChart => !!x && typeof (x as RecentChart).path === 'string');
  } catch {
    return [];
  }
}

function persistRecent() {
  try {
    localStorage.setItem(RECENT_KEY, JSON.stringify(recentCharts.value));
  } catch (e) {
    console.error('Failed to persist recent charts:', e);
  }
}

function rememberChart(info: ChartInfo | undefined, path: string) {
  const entry: RecentChart = {
    path,
    name: info?.name?.trim() || path.split(/[\\/]/).pop() || path,
    level: info?.level,
    charter: info?.charter,
    illustration: info?.illustration,
    at: Date.now(),
  };
  // De-duplicate by path so re-opening the same chart moves it to the top
  // instead of filling the list with copies.
  const next = [entry, ...recentCharts.value.filter((x) => x.path !== path)].slice(0, RECENT_LIMIT);
  recentCharts.value = next;
  persistRecent();
  lostCharts.delete(path);
  deckIndex.value = 0;
  void ensureCover(entry);
}

function forgetChart(path: string) {
  menuPath.value = null;
  recentCharts.value = recentCharts.value.filter((x) => x.path !== path);
  releaseCover(covers.get(path));
  covers.delete(path);
  lostCharts.delete(path);
  persistRecent();
  clampDeck();
}

/**
 * Resolves a chart's illustration and stores it as a blob URL. Failures are silent:
 * a chart with no illustration is legitimate, and one that is gone is reported by
 * `checkHistory`, not here.
 */
async function ensureCover(entry: RecentChart) {
  if (!entry.illustration || covers.has(entry.path) || coverInflight.has(entry.path)) return;
  coverInflight.add(entry.path);
  try {
    const url = await coverUrlFor(entry.path, entry.illustration);
    if (!disposed) covers.set(entry.path, url);
    else releaseCover(url);
  } catch {
    /* No illustration, or the path disappeared — `checkHistory` decides. */
  } finally {
    coverInflight.delete(entry.path);
  }
}

/* `chart_exists` is desktop-only. Where the backend does not offer it the probe is
   skipped for the rest of the session, so entries are never painted as lost just
   because the command is missing. */
let existenceProbe = true;

async function chartExists(path: string) {
  if (!existenceProbe) return true;
  try {
    return await invoke<boolean>('chart_exists', { path });
  } catch (e) {
    if (String(e).includes('not found')) {
      existenceProbe = false;
      return true;
    }
    return false;
  }
}

/**
 * The history outlives the files it points at, so every entry is probed once on
 * mount. Missing ones stay listed (the user may be about to restore the file)
 * but are greyed out and refuse to load.
 */
async function checkHistory() {
  await Promise.all(
    recentCharts.value.map(async (entry) => {
      if (!(await chartExists(entry.path))) lostCharts.add(entry.path);
    }),
  );
  warmDeck();
}

/* ---------- Carousel ---------- */

const deckIndex = ref(0);

function clampDeck() {
  const max = Math.max(0, recentCharts.value.length - 1);
  if (deckIndex.value > max) deckIndex.value = max;
}

const canPrev = computed(() => deckIndex.value > 0);
const canNext = computed(() => deckIndex.value < recentCharts.value.length - 1);

/**
 * Loads covers for the slides that can actually be seen. The history holds far
 * more entries than the strip ever shows, and decoding forty illustrations on
 * launch would be wasted work (and memory) — the expanded sheet warms the rest
 * only when it is opened.
 */
function warmDeck() {
  for (const index of [deckIndex.value - 1, deckIndex.value, deckIndex.value + 1]) {
    const entry = recentCharts.value[index];
    if (entry && !lostCharts.has(entry.path)) void ensureCover(entry);
  }
}

function moveDeck(step: number) {
  const next = deckIndex.value + step;
  if (next < 0 || next >= recentCharts.value.length) return;
  deckIndex.value = next;
}

watch(deckIndex, warmDeck);

/** Clicking a side slide brings it to the middle; clicking the middle opens it. */
function onSlideClick(index: number) {
  if (index !== deckIndex.value) {
    deckIndex.value = index;
    return;
  }
  openRecent(recentCharts.value[index]);
}

function openRecent(entry: RecentChart | undefined) {
  if (!entry) return;
  if (lostCharts.has(entry.path)) {
    toast(t('recent.lost'), 'error');
    return;
  }
  void loadChart(entry.path);
}

/* ---------- Expanded history ---------- */

const historyOpen = ref(false);
const historyQuery = ref('');
const historyInputRef = ref<HTMLInputElement>();
/** Card whose delete affordance was revealed by a right-click. */
const menuPath = ref<string | null>(null);

const filteredHistory = computed(() => {
  const q = historyQuery.value.trim().toLowerCase();
  if (!q) return recentCharts.value;
  return recentCharts.value.filter((entry) => [entry.name, entry.charter, entry.level].some((field) => field?.toLowerCase().includes(q)));
});

function openHistory() {
  historyQuery.value = '';
  menuPath.value = null;
  historyOpen.value = true;
  void nextTick(() => historyInputRef.value?.focus());
  // The sheet shows every entry at once, so every cover is worth loading here.
  for (const entry of recentCharts.value) if (!lostCharts.has(entry.path)) void ensureCover(entry);
}

function closeHistory() {
  historyOpen.value = false;
  menuPath.value = null;
}

function pickHistory(entry: RecentChart) {
  if (lostCharts.has(entry.path)) {
    toast(t('recent.lost'), 'error');
    return;
  }
  closeHistory();
  void loadChart(entry.path);
}

onMounted(async () => {
  recentCharts.value = readRecent();
  await checkHistory();
});

/** `WxH` → a compact "16:9"-style label; used on the render page. */
function aspectText(width: string, height: string) {
  const w = parseFloat(width);
  const h = parseFloat(height);
  if (isNaN(w) || isNaN(h) || h === 0) return '';
  return `${w}:${h}`;
}
</script>

<template>
  <div class="render-container">
    <!-- ==================================================================
         Launcher.

         A step page replaces this entirely rather than stacking over it, so the
         launcher is unmounted while a step is active — `v-if`, not `v-show`.
         ================================================================== -->
    <section v-if="!onStepPage" class="start-layer" :inert="showShortcuts">
      <div class="start-scroll" @click.self="menuPath = null">
        <div class="choose-stage">
          <!-- Expand: the whole history as a contact sheet, opened over this page. -->
          <div class="stage-toolbar">
            <mdui-tooltip :content="t('recent.expand')">
              <mdui-button-icon class="stage-expand" @click="openHistory">
                <mdui-icon-grid-view aria-hidden="true"></mdui-icon-grid-view>
                <span class="md-sr-only">{{ t('recent.expand') }}</span>
              </mdui-button-icon>
            </mdui-tooltip>
          </div>

          <!-- Clicking the page itself withdraws the right-click affordance. -->
          <div class="stage-main" @click.self="menuPath = null">
            <!-- ---------- Carousel ----------
                 Every slide is stacked at the centre and offset by its distance
                 from `deckIndex`, so the strip slides without measuring anything.
                 The two neighbours stay visible but sit back behind a 67% surface
                 veil, which is what makes the centre one read as chosen. -->
            <div v-if="recentCharts.length" class="deck" role="group" :aria-label="t('recent.title')">
              <button class="deck-arrow is-prev" type="button" :disabled="!canPrev" :aria-label="t('recent.prev')" @click="moveDeck(-1)">
                <mdui-icon-chevron-left aria-hidden="true"></mdui-icon-chevron-left>
              </button>

              <div class="deck-stage">
                <button
                  v-for="(item, i) in recentCharts"
                  :key="item.path"
                  type="button"
                  class="slide"
                  :class="{
                    'is-active': i === deckIndex,
                    'is-adjacent': Math.abs(i - deckIndex) === 1,
                    'is-far': Math.abs(i - deckIndex) > 1,
                    'is-lost': lostCharts.has(item.path),
                  }"
                  :style="{ '--i': i, '--active': deckIndex }"
                  :aria-current="i === deckIndex ? 'true' : undefined"
                  :aria-label="lostCharts.has(item.path) ? t('recent.lost') : item.name"
                  :title="lostCharts.has(item.path) ? t('recent.lost') : t('recent.open')"
                  @contextmenu.prevent="menuPath = item.path"
                  @click="onSlideClick(i)">
                  <span class="slide-cover">
                    <img v-if="covers.get(item.path)" :src="covers.get(item.path)!" alt="" draggable="false" />
                    <span v-else class="slide-cover-fallback">
                      <mdui-icon-image class="slide-cover-icon" aria-hidden="true"></mdui-icon-image>
                    </span>
                  </span>
                  <span class="slide-caption">
                    <span class="slide-name">{{ item.name }}</span>
                    <span class="slide-meta">{{ [item.level, item.charter].filter(Boolean).join(' · ') }}</span>
                  </span>
                  <!-- Right-click affordance, same as the sheet's: a bare white glyph
                       over the artwork, only on the card that was right-clicked. -->
                  <mdui-button-icon v-if="menuPath === item.path" class="slide-delete" :title="t('recent.remove')" @click.stop="forgetChart(item.path)">
                    <mdui-icon-delete--outlined aria-hidden="true"></mdui-icon-delete--outlined>
                    <span class="md-sr-only">{{ t('recent.remove') }}</span>
                  </mdui-button-icon>
                </button>
              </div>

              <button class="deck-arrow is-next" type="button" :disabled="!canNext" :aria-label="t('recent.next')" @click="moveDeck(1)">
                <mdui-icon-chevron-right aria-hidden="true"></mdui-icon-chevron-right>
              </button>
            </div>

            <!-- No history yet: the open actions are the only thing worth saying. -->
            <div v-else class="deck-empty">
              <mdui-icon-history--outlined class="deck-empty-icon" aria-hidden="true"></mdui-icon-history--outlined>
              <p class="md3-body">{{ t('recent.empty') }}</p>
            </div>

            <!-- ---------- Open actions ----------
                 One container, two halves: the pair reads as the page's single
                 primary decision, and each half lifts under the pointer. -->
            <div class="open-panel">
              <button class="open-action" type="button" @click="chooseChart(false)">
                <span class="open-action-icon">
                  <mdui-icon-folder-zip--outlined aria-hidden="true"></mdui-icon-folder-zip--outlined>
                </span>
                <span class="open-action-text">
                  <span class="open-action-title">{{ t('choose.archive') }}</span>
                  <span class="open-action-sub">.zip · .pez</span>
                </span>
              </button>
              <button class="open-action" type="button" @click="chooseChart(true)">
                <span class="open-action-icon">
                  <mdui-icon-folder--outlined aria-hidden="true"></mdui-icon-folder--outlined>
                </span>
                <span class="open-action-text">
                  <span class="open-action-title">{{ t('choose.folder') }}</span>
                  <span class="open-action-sub">{{ t('choose.folder-desc') }}</span>
                </span>
              </button>
            </div>
          </div>
        </div>
      </div>
    </section>

    <!-- ==================================================================
         Expanded history.

         Covers the whole content area (the app rail is outside this view and
         stays put) with the contact-sheet treatment borrowed from Batch Render:
         square tiles, no gutters, caption on the artwork. Click opens, right-click
         reveals the delete affordance, Esc goes back.
         ================================================================== -->
    <Transition name="fade">
      <section v-if="historyOpen" class="history-layer" role="dialog" aria-modal="true" :aria-label="t('recent.title')">
        <div class="history-scroll" @click.self="menuPath = null">
          <div v-if="!recentCharts.length" class="history-empty">
            <mdui-icon-history--outlined class="history-empty-icon" aria-hidden="true"></mdui-icon-history--outlined>
            <p class="md3-body">{{ t('recent.empty') }}</p>
          </div>
          <div v-else-if="!filteredHistory.length" class="history-empty">
            <mdui-icon-search class="history-empty-icon" aria-hidden="true"></mdui-icon-search>
            <p class="md3-body">{{ t('recent.no-match') }}</p>
          </div>

          <div v-else class="history-grid">
            <article
              v-for="item in filteredHistory"
              :key="item.path"
              class="history-card"
              :class="{ 'is-lost': lostCharts.has(item.path) }"
              role="button"
              tabindex="0"
              :aria-label="lostCharts.has(item.path) ? t('recent.lost') : item.name"
              :aria-disabled="lostCharts.has(item.path) ? 'true' : undefined"
              :title="lostCharts.has(item.path) ? t('recent.lost') : item.name"
              @click="pickHistory(item)"
              @contextmenu.prevent="menuPath = item.path"
              @keydown.enter.prevent="pickHistory(item)"
              @keydown.space.prevent="pickHistory(item)">
              <div class="history-media">
                <img v-if="covers.get(item.path)" class="history-image" :src="covers.get(item.path)!" alt="" draggable="false" loading="lazy" decoding="async" />
                <mdui-icon-image v-else class="history-media-icon" aria-hidden="true"></mdui-icon-image>
              </div>
              <span class="history-veil"></span>

              <mdui-button-icon v-if="menuPath === item.path" class="history-delete" :title="t('recent.remove')" @click.stop="forgetChart(item.path)">
                <mdui-icon-delete--outlined aria-hidden="true"></mdui-icon-delete--outlined>
                <span class="md-sr-only">{{ t('recent.remove') }}</span>
              </mdui-button-icon>

              <span class="history-caption">
                <span class="history-name">{{ item.name }}</span>
                <span class="history-meta">{{ item.level }}</span>
              </span>
            </article>
          </div>
        </div>

        <!-- Footer, on the same baseline as Batch Render's: the sheet is a grid of
             pictures, so the controls belong on the page edge below it rather than
             in a bar competing with the first row of covers. -->
        <footer class="history-foot">
          <mdui-tooltip :content="t('close')">
            <mdui-button-icon class="history-back" @click="closeHistory">
              <mdui-icon-arrow-back aria-hidden="true"></mdui-icon-arrow-back>
              <span class="md-sr-only">{{ t('close') }}</span>
            </mdui-button-icon>
          </mdui-tooltip>

          <input
            ref="historyInputRef"
            v-model="historyQuery"
            class="history-input"
            type="text"
            role="searchbox"
            :placeholder="t('recent.search')"
            :aria-label="t('recent.search')" />
        </footer>
      </section>
    </Transition>

    <!-- ==================================================================
         Steps 1..3 — plain pages.

         These used to be modal sheets stacked over the launcher. They are now
         ordinary full-area pages: the launcher is unmounted while a step is
         active, so there is no scrim, no depth sliver and no elevation to
         maintain — each step owns the whole content area.
         ================================================================== -->
    <Transition name="page">
      <section v-if="onStepPage" :key="step" class="step-page" :class="'is-' + step" :inert="previewRef?.isEditing || showShortcuts">
        <!-- ---------- Page app bar ---------- -->
        <header class="page-bar">
          <mdui-tooltip :content="t('prev-step')">
            <mdui-button-icon @click="goBack">
              <mdui-icon-arrow-back aria-hidden="true"></mdui-icon-arrow-back>
              <span class="md-sr-only">{{ t('prev-step') }}</span>
            </mdui-button-icon>
          </mdui-tooltip>

          <div class="page-heading">
            <h2 class="page-title md3-title-large">{{ surfaceTitle }}</h2>
            <!-- MD3 has no stepper; the current step is a pill and the rest are dots. -->
            <div class="step-dots">
              <template v-for="(s, i) in steps" :key="s">
                <span v-if="step === s" class="step-pill"></span>
                <span v-else class="step-dot" :class="{ 'is-done': stepIndex > i + 1 }"></span>
              </template>
            </div>
          </div>

          <div class="page-actions">
            <template v-if="step === 'options'">
              <mdui-button variant="text" @click="playChart">
                <mdui-icon-sports-esports slot="icon"></mdui-icon-sports-esports>
                {{ t('play') }}
              </mdui-button>
              <mdui-button variant="text" @click="previewChart">
                <mdui-icon-visibility slot="icon"></mdui-icon-visibility>
                {{ t('preview') }}
              </mdui-button>
            </template>
            <mdui-button v-if="step === 'config'" variant="filled" @click="moveNext">
              {{ t('next-step') }}
              <mdui-icon-arrow-forward slot="end-icon"></mdui-icon-arrow-forward>
            </mdui-button>
            <mdui-button v-else-if="step === 'options'" variant="filled" @click="moveNext">
              {{ t('render') }}
              <mdui-icon-arrow-forward slot="end-icon"></mdui-icon-arrow-forward>
            </mdui-button>
          </div>
        </header>

        <mdui-divider></mdui-divider>

        <!-- ---------- Page body ---------- -->
        <div class="page-body">
          <!-- Step 1: configure the parsed chart -->
          <div v-if="step === 'config'" class="config-body" ref="flipCardRef">
            <form v-if="chartInfo" ref="form" class="config-form" @submit.prevent>
              <div class="config-controls">
                <div class="field-group">
                  <span class="field-label">{{ t('aspect') }}</span>
                  <div class="aspect-row">
                    <MdTextField v-model="aspectWidth" variant="outlined" inputmode="decimal" required :label="'W'" class="aspect-field" />
                    <span class="aspect-sep">:</span>
                    <MdTextField v-model="aspectHeight" variant="outlined" inputmode="decimal" required :label="'H'" class="aspect-field" />
                  </div>
                </div>
                <div class="field-group">
                  <span class="field-label">{{ t('dim') }} — {{ Math.round(chartInfo.backgroundDim * 100) }}%</span>
                  <MdSlider v-model="chartInfo.backgroundDim" :min="0" :max="1" :step="0.01" :labelFormatter="dimLabel" :label="t('dim')" />
                </div>
                <div class="field-group field-toggle">
                  <span class="field-label">{{ t('hold_cover') }}</span>
                  <MdSwitch v-model="chartInfo.HoldPartialCover" :label="t('hold_cover')" />
                </div>
              </div>
              <div class="loading-preview-area">
                <ChartLoadingPreview
                  ref="previewRef"
                  :chart-info="chartInfo"
                  :cover-url="renderCover"
                  :aspect="tryParseAspect()"
                  :loading="illustrationLoading" />
              </div>
            </form>
          </div>

          <!-- Step 2: render options -->
          <div v-else-if="step === 'options'" class="options-body">
            <ConfigView ref="configView" :init-aspect-ratio="tryParseAspect()" />
          </div>

          <!-- Step 3: render summary -->
          <div v-else-if="step === 'render' && chartInfo" class="render-body">
            <div class="render-hero">
              <div class="render-cover">
                <img v-if="renderCover" :src="renderCover" class="cover-img" alt="" />
                <div v-else class="cover-placeholder">
                  <mdui-icon-music-note--outlined class="cover-icon"></mdui-icon-music-note--outlined>
                </div>
              </div>
              <div class="render-summary">
                <div class="render-heading">
                  <mdui-icon-videocam class="render-heading-icon"></mdui-icon-videocam>
                  <h3 class="md3-title-large">{{ t('render-started') }}</h3>
                </div>
                <p class="render-name">{{ chartInfo.name }}</p>
                <div class="render-chips">
                  <span class="meta-chip">{{ t('level') }} {{ chartInfo.level }}</span>
                  <span class="meta-chip">{{ aspectText(aspectWidth, aspectHeight) }}</span>
                  <span v-if="durationText" class="meta-chip">{{ t('duration') }} {{ durationText }}</span>
                </div>
              </div>
            </div>

            <div class="info-rows">
              <div class="info-row">
                <span class="info-label">{{ t('charter') }}</span>
                <span class="info-value">{{ chartInfo.charter }}</span>
              </div>
              <div v-if="chartInfo.composer" class="info-row">
                <span class="info-label">{{ t('composer') }}</span>
                <span class="info-value">{{ chartInfo.composer }}</span>
              </div>
              <div v-if="chartInfo.illustrator" class="info-row">
                <span class="info-label">{{ t('illustrator') }}</span>
                <span class="info-value">{{ chartInfo.illustrator }}</span>
              </div>
            </div>

            <!-- `<mdui-linear-progress>` runs 0–1, while `renderProgress` is a percentage. -->
            <div v-if="renderProgress !== undefined" class="render-progress">
              <mdui-linear-progress :value="renderProgress / 100"></mdui-linear-progress>
              <p class="progress-text md3-caption">{{ renderMsg }}</p>
            </div>

            <div class="render-actions">
              <mdui-button variant="tonal" @click="router.push({ name: 'tasks' })">
                <mdui-icon-view-list slot="icon"></mdui-icon-view-list>
                {{ t('see-tasks') }}
              </mdui-button>
              <mdui-button variant="filled" @click="resetAndGoChoose">
                <mdui-icon-add slot="icon"></mdui-icon-add>
                {{ t('next-chart') }}
              </mdui-button>
            </div>
          </div>
        </div>
      </section>
    </Transition>

    <!-- ==================================================================
         Transient layers — drag affordance, parse spinner, shortcut help.
         ================================================================== -->

    <Transition name="fade">
      <div v-if="fileHovering" class="overlay">
        <div class="overlay-card drop-zone">
          <mdui-icon-download class="drop-icon"></mdui-icon-download>
          <p class="drop-text">{{ t('choose-drop') }}</p>
        </div>
      </div>
    </Transition>

    <Transition name="fade">
      <div v-if="parsingChart" class="overlay">
        <div class="overlay-card parse-card" role="status">
          <mdui-circular-progress class="parse-spinner"></mdui-circular-progress>
          <span>{{ t('parsing') }}</span>
        </div>
      </div>
    </Transition>

    <!-- Shortcut reference. Its own floating layer, so it stacks above the wizard. -->
    <Transition name="fade">
      <div v-if="showShortcuts" class="overlay" role="dialog" aria-modal="true" aria-labelledby="shortcut-title" v-focus-trap="showShortcuts" @click.self="showShortcuts = false">
        <div class="overlay-card shortcut-card">
          <div class="shortcut-head">
            <h3 id="shortcut-title" class="md3-title-large">{{ t('shortcuts.title') }}</h3>
            <mdui-button-icon @click="showShortcuts = false">
              <mdui-icon-close aria-hidden="true"></mdui-icon-close>
              <span class="md-sr-only">{{ t('shortcuts.close') }}</span>
            </mdui-button-icon>
          </div>
          <ul class="shortcut-list">
            <li>
              <span>{{ t('shortcuts.close') }}</span>
              <kbd>Esc</kbd>
            </li>
            <li>
              <span>{{ t('shortcuts.next') }}</span>
              <kbd>→</kbd>
            </li>
            <li>
              <span>{{ t('shortcuts.back') }}</span>
              <kbd>←</kbd>
            </li>
            <li>
              <span>{{ t('shortcuts.open') }}</span>
              <span class="key-group"><kbd>Ctrl</kbd><kbd>O</kbd></span>
            </li>
            <li>
              <span>{{ t('shortcuts.help') }}</span>
              <kbd>?</kbd>
            </li>
          </ul>
          <p class="md3-caption shortcut-hint">{{ t('shortcuts.hint') }}</p>
        </div>
      </div>
    </Transition>
  </div>
</template>

<style scoped lang="scss">
@use './styles/breakpoints' as bp;
@use './styles/states' as st;
@use './styles/motion' as mo;

@font-face {
  font-family: 'Ubuntu';
  src: url('./assets/Ubuntu-Regular.ttf') format('truetype');
  font-display: swap;
}

/* ============================================================
   RenderView — MD3 page architecture

   .start-layer   the launcher (mounted only while no step is active)
   .step-page     config / options / render, each a full-area page
   .overlay       transient drag / parse / help layers

   The three steps are peers, not stacked modal sheets: switching between them
   unmounts the launcher rather than dimming it, so there is no scrim and no
   elevation to maintain. Only the transient layers float.
   ============================================================ */

.render-container {
  /* Same corner settings as Batch Render (`.batch-layout`): this screen is a wall
     of pictures, so pills become soft rectangles and surfaces lose the stock
     extra-large sweep. Overriding the tokens here reaches every surface in the
     view — launcher, carousel, step pages and the history sheet — and into mdui's
     shadow roots, which read the same custom properties. */
  --mdui-shape-corner-extra-small: 2px;
  --mdui-shape-corner-small: 4px;
  --mdui-shape-corner-medium: 6px;
  --mdui-shape-corner-large: 8px;
  --mdui-shape-corner-extra-large: 10px;
  --mdui-shape-corner-full: 8px;

  position: relative;
  display: flex;
  flex-direction: column;
  height: 100%;
  width: 100%;
  overflow: hidden;
}

/* ============================================================
   Layer 0 — Start screen

   One centred column: the history carousel, then the two open actions. The
   expand button sits in the top-right corner, on the page rather than in a bar,
   so nothing competes with the carousel for the top edge.
   ============================================================ */
.start-layer {
  position: absolute;
  inset: 0;
  overflow: hidden;
}

.start-scroll {
  height: 100%;
  overflow-y: auto;
  scroll-behavior: smooth;
}

.choose-stage {
  display: flex;
  flex-direction: column;
  min-height: 100%;
  padding: 8px 8px 32px;
}

.stage-toolbar {
  display: flex;
  justify-content: flex-end;
  flex-shrink: 0;
}

/* `justify-content: center` with `min-height: 100%` above keeps the pair centred
   in whatever height the window has, and lets them scroll from the top once the
   window is too short — a fixed centring would cut the label off. */
.stage-main {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 20px;
  padding: 0 24px;
  min-width: 0;
}

/* ---------- Carousel ----------
   A film strip: every slide is pinned to the stage's centre and shifted left or
   right by its distance from the current index. The neighbours are *much*
   smaller than the card in the middle — small cover-only tiles peeking in from
   each side, which is what keeps the strip compact. The arithmetic is pure CSS
   (`--i` and `--active` are bound per slide), so stepping through the history
   re-renders one class and the browser animates the rest — no measuring, no
   scroll synchronisation. */
.deck {
  --w: 320px;
  /* How much smaller a neighbour is. The centre card keeps scale 1; this is the
     number that decides how "compact" the strip looks. */
  --side-scale: 0.72;
  /* The centre card runs *over* its neighbours instead of standing beside them:
     it covers this share of each side tile, so the three cards interlock. */
  --side-overlap: 0.3;
  /* Centre-to-centre distance: half of each card's *scaled* width, minus the
     overlap the centre card takes out of the neighbour. */
  --step: calc(var(--w) / 2 + (var(--w) * var(--side-scale)) / 2 - var(--w) * var(--side-scale) * var(--side-overlap));

  position: relative;
  /* Only as wide as the strip plus the arrows: a full-width deck would leave the
     arrows floating far out in the page, detached from the tiles they step between. */
  width: 100%;
  max-width: calc(2 * var(--step) + var(--w) * var(--side-scale) + 136px);
  margin-inline: auto;
}

.deck-stage {
  position: relative;
  width: 100%;
  height: 292px;
  /* The neighbours are clipped by the stage edges — that crop is what tells the
     user the strip continues — and the far slides are stacked off to the side
     where they would otherwise widen the page. */
  overflow: hidden;
}

/* Floating over the strip's ends rather than sitting in the flow: the arrows
   belong to the carousel, and reserving a column for them would pull the cards
   off-centre in a wide window. */
.deck-arrow {
  position: absolute;
  top: 50%;
  z-index: 3;
  display: flex;
  align-items: center;
  justify-content: center;
  width: 48px;
  height: 48px;
  padding: 0;
  border: none;
  border-radius: var(--mdui-shape-corner-full);
  background-color: rgba(var(--mdui-color-surface-container-highest), 0.92);
  box-shadow: var(--mdui-elevation-level1);
  color: rgb(var(--mdui-color-on-surface));
  font-size: 1.5rem;
  cursor: pointer;
  transform: translateY(-50%);
  transition-property: transform, box-shadow, opacity;
  transition-duration: var(--app-motion-duration-bouncy), var(--app-motion-duration-effects-default), var(--app-motion-duration-effects-fast);
  transition-timing-function:
    var(--app-motion-spring-bouncy, var(--mdui-motion-easing-emphasized-decelerate)), var(--app-motion-spring-effects-default, var(--mdui-motion-easing-standard)),
    var(--app-motion-spring-effects-fast, var(--mdui-motion-easing-standard));
}

.deck-arrow.is-prev {
  inset-inline-start: 12px;
}

.deck-arrow.is-next {
  inset-inline-end: 12px;
}

.deck-arrow:hover {
  transform: translateY(-50%) scale(1.06);
  box-shadow: var(--mdui-elevation-level2);
}

.deck-arrow:active {
  transform: translateY(-50%) scale(0.94);
}

.deck-arrow:focus-visible {
  outline: 2px solid rgb(var(--mdui-color-primary));
  outline-offset: 2px;
}

.deck-arrow[disabled] {
  opacity: 0;
  pointer-events: none;
}

.slide {
  @include st.interactive;

  position: absolute;
  top: 50%;
  left: 50%;
  width: var(--w);
  padding: 0;
  border: none;
  border-radius: var(--mdui-shape-corner-extra-large);
  background-color: rgb(var(--mdui-color-surface-container-low));
  color: inherit;
  font: inherit;
  text-align: start;
  overflow: hidden;
  z-index: 1;

  transform: translate(-50%, -50%) translateY(var(--slide-lift, 0px)) translateX(calc((var(--i) - var(--active)) * var(--step))) scale(var(--side-scale));

  /* Position and size are spatial and may overshoot; the fade is an effect and
     must not. Two categories, two clocks — hence the explicit per-property
     transitions instead of one shared `transition`. */
  transition-property: transform, opacity, box-shadow;
  transition-duration: var(--app-motion-duration-spatial-default), var(--app-motion-duration-effects-fast), var(--app-motion-duration-effects-default);
  transition-timing-function:
    var(--app-motion-spring-spatial-default, var(--mdui-motion-easing-emphasized-decelerate)), var(--app-motion-spring-effects-fast, var(--mdui-motion-easing-standard)),
    var(--app-motion-spring-effects-default, var(--mdui-motion-easing-standard));
}

.slide.is-active {
  z-index: 2;
  opacity: 1;
  box-shadow: var(--mdui-elevation-level2);
  transform: translate(-50%, -50%) translateX(calc((var(--i) - var(--active)) * var(--step))) scale(1);
}

/* The neighbours are pushed back by opacity rather than a veil: at this size
   they are cover-only tiles, and dimming the whole tile is what makes the centre
   one read as the chosen card. They also ride high by half the caption row: the
   centre card's caption sits *under* its artwork, so aligning the tile centres
   would leave the neighbours looking sagged against the artwork itself. */
.slide.is-adjacent {
  --slide-lift: -1.875rem;
  opacity: 0.5;
}

/* Slides beyond the two neighbours are parked off-stage; `visibility` rather
   than `display` keeps the transition that brings them back. */
.slide.is-far {
  opacity: 0;
  pointer-events: none;
}

.slide.is-lost .slide-cover {
  filter: grayscale(1) brightness(0.72);
}

.slide-cover {
  display: block;
  aspect-ratio: 16 / 10;
  background-color: rgb(var(--mdui-color-surface-container-high));
}

.slide-cover img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
  -webkit-user-drag: none;
}

.slide-cover-fallback {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  height: 100%;
}

.slide-cover-icon {
  font-size: 2.25rem;
  color: rgba(var(--mdui-color-on-surface-variant), 0.55);
}

.slide-caption {
  display: flex;
  flex-direction: column;
  gap: 2px;
  padding: 12px 16px 14px;
  /* Collapses on the neighbours: a scaled-down name would be unreadable, and the
     tile reads better as pure artwork. Animating `max-height` rather than
     switching display keeps the card from jumping when it becomes the centre
     one — the card is centred by a translate, so it grows outwards evenly. */
  max-height: 4rem;
  overflow: hidden;
  transition-property: max-height, padding, opacity;
  transition-duration: var(--app-motion-duration-spatial-default), var(--app-motion-duration-spatial-default), var(--app-motion-duration-effects-fast);
  transition-timing-function:
    var(--app-motion-spring-spatial-default, var(--mdui-motion-easing-emphasized-decelerate)),
    var(--app-motion-spring-spatial-default, var(--mdui-motion-easing-emphasized-decelerate)), var(--app-motion-spring-effects-fast, var(--mdui-motion-easing-standard));
}

.slide:not(.is-active) .slide-caption {
  max-height: 0;
  padding-block: 0;
  opacity: 0;
}

.slide-name {
  font-size: var(--mdui-typescale-title-small-size);
  font-weight: var(--mdui-typescale-title-small-weight);
  line-height: 1.25;
  color: rgb(var(--mdui-color-on-surface));
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.slide-meta {
  min-height: 1em;
  font-size: var(--mdui-typescale-label-small-size);
  line-height: 1.3;
  color: rgb(var(--mdui-color-on-surface-variant));
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* ---------- Empty history ---------- */
.deck-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 12px;
  min-height: 220px;
  text-align: center;
}

.deck-empty-icon {
  font-size: 2.5rem;
  color: rgb(var(--mdui-color-outline));
}

/* ---------- Open actions ----------
   One container, two halves. The pair is the page's single decision, so it is
   drawn as one surface with a shared frame rather than two loose buttons; each
   half lifts under the pointer. */
.open-panel {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 10px;
  width: 100%;
  max-width: 560px;
  padding: 10px;
  border-radius: var(--mdui-shape-corner-extra-large);
  background-color: rgb(var(--mdui-color-surface-container-low));
}

.open-action {
  @include st.interactive;

  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 16px;
  min-height: 60px;
  border: none;
  border-radius: var(--mdui-shape-corner-large);
  background-color: rgb(var(--mdui-color-surface-container-high));
  color: inherit;
  font: inherit;
  text-align: start;

  transform: translateY(0);
  transition-property: transform, box-shadow;
  transition-duration: var(--app-motion-duration-bouncy), var(--app-motion-duration-spatial-default);
  transition-timing-function:
    var(--app-motion-spring-bouncy, var(--mdui-motion-easing-emphasized-decelerate)), var(--app-motion-spring-spatial-default, var(--mdui-motion-easing-emphasized-decelerate));
}

/* The lift is the asked-for affordance: the pointer rests on one button and that
   one button alone rises. */
.open-action:hover {
  transform: translateY(-3px);
  box-shadow: var(--mdui-elevation-level2);
}

.open-action:active {
  transform: translateY(-1px) scale(0.985);
  transition-duration: var(--mdui-motion-duration-short3), var(--app-motion-duration-effects-fast);
  transition-timing-function: var(--mdui-motion-easing-standard-accelerate), var(--mdui-motion-easing-standard);
}

.open-action-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 2.5rem;
  height: 2.5rem;
  border-radius: var(--mdui-shape-corner-full);
  background-color: rgb(var(--mdui-color-secondary-container));
  color: rgb(var(--mdui-color-on-secondary-container));
  font-size: 1.25rem;
}

.open-action-text {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.open-action-title {
  font-size: var(--mdui-typescale-title-small-size);
  font-weight: var(--mdui-typescale-title-small-weight);
  line-height: 1.3;
  color: rgb(var(--mdui-color-on-surface));
}

.open-action-sub {
  font-size: var(--mdui-typescale-label-small-size);
  line-height: 1.3;
  color: rgb(var(--mdui-color-on-surface-variant));
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

/* ============================================================
   Expanded history — contact sheet

   Covers the whole content area (the app rail lives outside this view and
   stays put). Square tiles, no gutters: the picture edge is the separation,
   which is what makes a wall of covers read as one sheet.
   ============================================================ */
.history-layer {
  position: absolute;
  inset: 0;
  z-index: 30;
  display: flex;
  flex-direction: column;
  /* The same page margin Batch Render gives its sheet, so the two grids line up
     when the user steps between them. */
  height: 100%;
  padding: 20px;
  box-sizing: border-box;
  background-color: rgb(var(--mdui-color-surface));
}

.history-scroll {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overflow-x: hidden;
}

/* Controls sit under the sheet, on the page itself — Batch Render's footer, moved
   into this view: an outlined field rather than a filled one, because the wall of
   covers is already the loud thing here. */
.history-foot {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-shrink: 0;
  padding: 8px 0 0;
  height: 44px;
  box-sizing: content-box;
}

/* Leaving the sheet is a step back, not a way to clear the query, so the back
   button stands outside the field at its leading edge. */
.history-back {
  flex-shrink: 0;
}

.history-input {
  flex: 1 1 auto;
  min-width: 120px;
  height: 100%;
  padding: 0 12px;
  border: 1px solid rgb(var(--mdui-color-outline-variant));
  border-radius: var(--mdui-shape-corner-full);
  background-color: transparent;
  color: rgb(var(--mdui-color-on-surface));
  font-family: inherit;
  font-size: var(--mdui-typescale-body-medium-size);
  transition-property: border-color;
  transition-duration: var(--mdui-motion-duration-short4);
  transition-timing-function: var(--mdui-motion-easing-standard);
}

.history-input:focus-visible {
  outline: 2px solid rgb(var(--mdui-color-primary));
  outline-offset: 2px;
  border-color: rgb(var(--mdui-color-primary));
}

.history-input::placeholder {
  color: rgb(var(--mdui-color-on-surface-variant));
}

.history-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
  gap: 2px;
}

.history-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 16px;
  min-height: 60vh;
  text-align: center;
}

.history-empty-icon {
  font-size: 4rem;
  color: rgb(var(--mdui-color-outline));
}

.history-card {
  position: relative;
  aspect-ratio: 1;
  overflow: hidden;
  background-color: rgb(var(--mdui-color-surface-container-high));
  cursor: pointer;
  user-select: none;
  contain: layout paint style;
}

.history-card:focus-visible {
  outline: 2px solid rgb(var(--mdui-color-primary));
  outline-offset: -2px;
}

/* Lost charts stay in the list — the file may be coming back — but they are
   visibly dead and refuse to open. */
.history-card.is-lost {
  cursor: not-allowed;
}

.history-card.is-lost .history-media {
  filter: grayscale(1) brightness(0.7);
}

.history-media {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  @include mo.bouncy(transform);
}

.history-card:hover .history-media {
  transform: scale(1.04);
}

.history-image {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
  /* Off, so the picture can never become the target of a native image drag. */
  pointer-events: none;
  -webkit-user-drag: none;
}

.history-media-icon {
  font-size: 2rem;
  color: rgba(var(--mdui-color-on-surface-variant), 0.55);
}

.history-veil {
  position: absolute;
  inset: auto 0 0;
  height: 56%;
  pointer-events: none;
  background: linear-gradient(to top, rgba(0, 0, 0, 0.74), rgba(0, 0, 0, 0.34) 46%, transparent);
}

.history-caption {
  position: absolute;
  inset: auto 0 0;
  display: flex;
  flex-direction: column;
  gap: 1px;
  padding: 8px 10px;
  pointer-events: none;
  color: #fff;
}

.history-name {
  font-size: var(--mdui-typescale-title-small-size);
  font-weight: 500;
  line-height: 1.25;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.history-meta {
  font-size: var(--mdui-typescale-label-small-size);
  color: rgba(255, 255, 255, 0.72);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

/* Right-click affordance: a bare white glyph over the artwork, fading in rather
   than popping. */
.slide-delete {
  position: absolute;
  top: 0;
  inset-inline-end: 0;
  z-index: 3;
  --mdui-color-on-surface-variant: 255, 255, 255;
  filter: drop-shadow(0 1px 3px rgba(0, 0, 0, 0.8));
  animation: history-delete-in var(--app-motion-duration-effects-fast) var(--mdui-motion-easing-standard);
}

.history-delete {
  position: absolute;
  top: 0;
  inset-inline-end: 0;
  --mdui-color-on-surface-variant: 255, 255, 255;
  filter: drop-shadow(0 1px 3px rgba(0, 0, 0, 0.8));
  animation: history-delete-in var(--app-motion-duration-effects-fast) var(--mdui-motion-easing-standard);
}

@keyframes history-delete-in {
  from {
    opacity: 0;
    transform: scale(0.82);
  }
  to {
    opacity: 1;
    transform: none;
  }
}

/* ============================================================
   Step pages

   Plain full-area pages, not modal sheets: no scrim, no elevation, no depth
   sliver. The page owns the whole content area beside the app rail.
   ============================================================ */
.step-page {
  position: absolute;
  inset: 0;
  display: flex;
  flex-direction: column;
  min-height: 0;
  background-color: rgb(var(--mdui-color-surface));
}

/* ---------- Page app bar ---------- */
.page-bar {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-shrink: 0;
  height: 64px;
  padding: 0 16px 0 8px;
  background-color: rgb(var(--mdui-color-surface));
}

.page-heading {
  display: flex;
  align-items: center;
  gap: 14px;
  flex: 1;
  min-width: 0;
}

.page-title {
  margin: 0;
  color: rgb(var(--mdui-color-on-surface));
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.page-actions {
  display: flex;
  align-items: center;
  gap: 4px;
  flex-shrink: 0;
}

/* mdui sizes icon buttons at 2.5rem (40dp), below MD3's 48dp minimum touch
   target, and its `overflow: hidden` blocks the pseudo-element trick. Growing
   the box and pulling it back with a negative margin raises the target without
   letting the bigger box reflow the bar. */
.page-bar mdui-button-icon {
  min-width: 48px;
  min-height: 48px;
  margin: -4px;
}

.step-dots {
  display: flex;
  align-items: center;
  gap: 6px;
}

.step-pill {
  width: 24px;
  height: 8px;
  border-radius: var(--mdui-shape-corner-full);
  background-color: rgb(var(--mdui-color-primary));
  transition: width var(--mdui-motion-duration-medium2) var(--mdui-motion-easing-emphasized);
}

.step-dot {
  width: 8px;
  height: 8px;
  border-radius: var(--mdui-shape-corner-full);
  background-color: rgb(var(--mdui-color-outline-variant));
  transition: background-color var(--mdui-motion-duration-short4) var(--mdui-motion-easing-standard);
}

.step-dot.is-done {
  background-color: rgb(var(--mdui-color-primary));
}

/* ---------- Page body ---------- */
.page-body {
  flex: 1;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

/* ============================================================
   Config surface
   ============================================================ */
.config-body {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 20px 24px 24px;
}

.config-form {
  display: flex;
  flex-direction: column;
  gap: 20px;
  min-height: 100%;
}

.config-controls {
  display: grid;
  grid-template-columns: minmax(200px, 1fr) minmax(200px, 1.25fr) minmax(160px, 0.75fr);
  align-items: center;
  gap: 32px;
  flex-shrink: 0;
}

.loading-preview-area {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  flex: 1;
  min-width: 0;
  min-height: 0;
}

.field-group {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.field-label {
  font-size: var(--mdui-typescale-label-large-size);
  font-weight: var(--mdui-typescale-label-large-weight);
  line-height: var(--mdui-typescale-label-large-line-height);
  letter-spacing: var(--mdui-typescale-label-large-tracking);
  color: rgb(var(--mdui-color-on-surface-variant));
}

.aspect-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.aspect-field {
  flex: 1;
  min-width: 0;
}

.aspect-sep {
  font-size: var(--mdui-typescale-title-large-size);
  color: rgb(var(--mdui-color-on-surface-variant));
}

.field-toggle {
  flex-direction: row;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
}

/* ============================================================
   Options surface — ConfigView fills it edge to edge
   ============================================================ */
.options-body {
  flex: 1;
  min-height: 0;
  overflow: hidden;
}

/* ============================================================
   Render surface
   ============================================================ */
.render-body {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 24px;
}

.render-hero {
  display: flex;
  gap: 20px;
  align-items: center;
}

.render-cover {
  width: 168px;
  height: 168px;
  flex-shrink: 0;
  border-radius: var(--mdui-shape-corner-extra-large);
  overflow: hidden;
  background-color: rgb(var(--mdui-color-surface-container-highest));
  display: flex;
  align-items: center;
  justify-content: center;
}

.cover-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.cover-placeholder {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 100%;
  height: 100%;
}

.cover-icon {
  font-size: 2.5rem;
  color: rgb(var(--mdui-color-outline));
}

.render-summary {
  display: flex;
  flex-direction: column;
  gap: 8px;
  min-width: 0;
  flex: 1;
}

.render-heading {
  display: flex;
  align-items: center;
  gap: 10px;
}

.render-heading-icon {
  font-size: 1.5rem;
  color: rgb(var(--mdui-color-primary));
}

.render-heading h3 {
  margin: 0;
  color: rgb(var(--mdui-color-on-surface));
}

.render-name {
  margin: 0;
  font-size: var(--mdui-typescale-body-large-size);
  line-height: var(--mdui-typescale-body-large-line-height);
  color: rgb(var(--mdui-color-on-surface-variant));
  overflow: hidden;
  text-overflow: ellipsis;
}

.render-chips {
  display: flex;
  gap: 8px;
  flex-wrap: wrap;
}

/* Static metadata pills — the same shape as a chip without the interaction. */
.meta-chip {
  padding: 4px 12px;
  border-radius: var(--mdui-shape-corner-small);
  border: 1px solid rgb(var(--mdui-color-outline-variant));
  font-size: var(--mdui-typescale-label-large-size);
  line-height: var(--mdui-typescale-label-large-line-height);
  color: rgb(var(--mdui-color-on-surface-variant));
}

.info-rows {
  display: flex;
  flex-direction: column;
  background-color: rgb(var(--mdui-color-surface-container));
  border-radius: var(--mdui-shape-corner-large);
  padding: 4px 16px;
}

.info-row {
  display: flex;
  justify-content: space-between;
  gap: 12px;
  padding: 10px 0;
  border-bottom: 1px solid rgba(var(--mdui-color-outline-variant), 0.5);
  font-size: var(--mdui-typescale-body-medium-size);
  line-height: var(--mdui-typescale-body-medium-line-height);
}

.info-row:last-child {
  border-bottom: none;
}

.info-label {
  color: rgb(var(--mdui-color-on-surface-variant));
}

.info-value {
  color: rgb(var(--mdui-color-on-surface));
  text-align: right;
  word-break: break-word;
}

.render-progress {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.progress-text {
  margin: 0;
  text-align: center;
}

.render-actions {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
  flex-wrap: wrap;
  margin-top: auto;
  padding-top: 8px;
}

/* ============================================================
   Layer 2 — Transient overlays
   ============================================================ */
.overlay {
  position: absolute;
  inset: 0;
  z-index: 40;
  display: flex;
  align-items: center;
  justify-content: center;
  background-color: rgba(var(--mdui-color-scrim), 0.4);
}

.overlay-card {
  background-color: rgb(var(--mdui-color-surface-container-high));
  border-radius: var(--mdui-shape-corner-extra-large);
  box-shadow: var(--mdui-elevation-level3);
  color: rgb(var(--mdui-color-on-surface));
}

.drop-zone {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  padding: 48px;
  border: 2px dashed rgb(var(--mdui-color-primary));
}

.drop-icon {
  font-size: 3rem;
  color: rgb(var(--mdui-color-primary));
}

.drop-text {
  margin: 0;
  font-size: var(--mdui-typescale-title-medium-size);
  font-weight: var(--mdui-typescale-title-medium-weight);
  line-height: var(--mdui-typescale-title-medium-line-height);
}

.parse-card {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 24px 32px;
}

.parse-spinner {
  width: 2rem;
  height: 2rem;
}

/* ---------- Shortcut help ---------- */
.shortcut-card {
  display: flex;
  flex-direction: column;
  gap: 12px;
  width: min(420px, 90vw);
  padding: 20px;
  background-color: rgb(var(--mdui-color-surface-container-high));
  box-shadow: var(--mdui-elevation-level5);
}

.shortcut-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.shortcut-head h3 {
  margin: 0;
  color: rgb(var(--mdui-color-on-surface));
}

.shortcut-list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.shortcut-list li {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 8px 0;
  color: rgb(var(--mdui-color-on-surface));
  font-size: var(--mdui-typescale-body-medium-size);
}

.key-group {
  display: inline-flex;
  gap: 4px;
}

.shortcut-list kbd {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 28px;
  padding: 3px 8px;
  border-radius: var(--mdui-shape-corner-small);
  background-color: rgb(var(--mdui-color-surface-container-highest));
  color: rgb(var(--mdui-color-on-surface-variant));
  font-family: 'Roboto Mono', Consolas, monospace;
  font-size: var(--mdui-typescale-label-medium-size);
}

.shortcut-hint {
  margin: 0;
}

/* ============================================================
   Motion

   Step pages are peers along the horizontal axis, so they slide (shared-axis X)
   on a spatial spring; the transient overlays are not spatially related to what
   they cover, so they use MD3 fade-through instead of a slide.
   ============================================================ */
.page-enter-active {
  @include mo.spatial((opacity, transform));
}

.page-leave-active {
  transition-property: opacity, transform;
  transition-duration: var(--mdui-motion-duration-short4);
  transition-timing-function: var(--mdui-motion-easing-emphasized-accelerate);
}

.page-enter-from {
  opacity: 0;
  transform: translateX(16px);
}

.page-leave-to {
  opacity: 0;
  transform: translateX(-16px);
}

/* MD3 fade-through: the outgoing card shrinks away, the incoming one fades in
   from slightly oversized. */
.fade {
  @include mo.fade-through(0.92);
}

/* The scrim itself only needs an opacity change — scaling it would reveal the
   edges of the surface behind. */
.fade-enter-active .overlay,
.fade-leave-active .overlay {
  transition: opacity var(--app-motion-duration-effects-fast) var(--app-motion-spring-effects-fast);
}

/* ============================================================
   Responsive — MD3 window size classes
   ============================================================ */

/* Compact (< 600px): single column. */
@include bp.compact {
  /* The carousel shrinks with the window rather than clipping the neighbours:
     at phone width a single card plus a sliver of each side is all that fits. */
  .deck {
    --w: 232px;
  }
  .deck-stage {
    height: 226px;
  }
  .deck-arrow {
    display: none;
  }
  .stage-main {
    gap: 14px;
    padding: 0 12px;
  }
  .open-panel {
    grid-template-columns: 1fr;
  }
  .history-layer {
    padding: 12px;
  }
  .choose-stage {
    padding: 8px 8px 32px;
  }
  .history-grid {
    grid-template-columns: repeat(auto-fill, minmax(120px, 1fr));
  }
  .page-bar {
    height: 56px;
  }
  /* Icon-only primary actions; the icons carry the meaning in a cramped bar. */
  .page-actions mdui-button::part(label) {
    display: none;
  }
  .config-controls {
    grid-template-columns: 1fr;
    gap: 16px;
  }
  .render-hero {
    flex-direction: column;
    align-items: flex-start;
  }
  .render-cover {
    width: 100%;
    height: 140px;
  }
  .config-body,
  .render-body {
    padding: 16px;
  }
}

/* Medium (600–839px): two columns. */
@include bp.medium {
  .config-controls {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 16px 24px;
  }
  .config-controls .field-toggle {
    grid-column: 1 / -1;
  }
  .deck {
    --w: 280px;
  }
  .deck-stage {
    height: 262px;
  }
}

/* Expanded (≥ 840px): roomier gutters. */
@include bp.expanded {
  .deck {
    --w: 360px;
  }
  .deck-stage {
    height: 320px;
  }
  .page-bar {
    padding: 0 24px 0 12px;
  }
}
</style>
