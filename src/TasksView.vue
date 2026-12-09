<i18n>
en:
  empty: Nothing here

  status:
    pending: Pending…
    loading: Loading…
    mixing: Mixing…
    saving: Saving to the gallery…
    rendering: "Exporting { fps } FPS · estimated to end { estimate }"
    done: Done, took { duration }
    canceled: Canceled
    failed: Failed

  cancel: Cancel
  error: Error
  output: Output

  show-output: Show Output
  show-log: Show Log
  show-in-folder: Open Folder

  status-chip:
    pending: Pending
    loading: Loading
    mixing: Mixing
    saving: Saving
    rendering: Rendering
    done: Done
    canceled: Canceled
    failed: Failed

  detail:
    progress: Progress

zh-CN:
  empty: 空空如也

  status:
    pending: 等待中…
    loading: 加载中…
    mixing: 混音中…
    saving: 正在保存到相册…
    rendering: "导出中 { fps } FPS · 预计 { estimate } 结束"
    done: 已完成，耗时总时间 { duration }
    canceled: 已取消
    failed: 失败

  cancel: 取消
  error: 错误
  output: 输出

  show-output: 查看输出
  show-log: 查看日志
  show-in-folder: 打开文件夹

  status-chip:
    pending: 等待中
    loading: 加载中
    mixing: 混音中
    saving: 保存中
    rendering: 渲染中
    done: 已完成
    canceled: 已取消
    failed: 失败

  detail:
    progress: 进度

</i18n>

<script setup lang="ts">
import { ref, onUnmounted, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import type { Task, TaskStatus } from './model';
import { invoke } from '@tauri-apps/api/core';
import { getOutputPathArg } from './outputPath';
import { convertFileSrc } from '@tauri-apps/api/core';
import moment from 'moment';
import { toastError } from './common';
import { announce } from './a11y';
import LogWindow from './components/LogWindow.vue';

const { t } = useI18n();

/*
 * M3 linear wavy progress geometry, matched to LinearProgressIndicatorTokens:
 * 4px stroke, 3px amplitude, 40px wavelength, 4px track gap.
 * The active segment is a sine wave; the track is a straight line separated by
 * a gap. One long sine path is translated at the display refresh rate, while
 * the head glides toward each polled value on MD3's progress spring. The round
 * tail cap is drawn past the clip and follows the same sine, so the wave meets
 * it in phase and the stroke ends in a semicircle.
 */
const WAVE_WIDTH = 240;
const WAVE_HEIGHT = 16;
const WAVE_CENTER = WAVE_HEIGHT / 2;
const WAVE_STROKE = 4;
const WAVE_CAP = WAVE_STROKE / 2;
const WAVE_AMPLITUDE = 3;
const WAVELENGTH = 40;
const WAVE_GAP = 4;
const WAVE_SAMPLE_STEP = 3;
const WAVE_OVERSCAN = WAVELENGTH * 2;
const FREQUENCY = (Math.PI * 2) / WAVELENGTH;

/** M3 fades the wave in over the first 10% and out over the last 5%. */
function waveAmplitude(progress: number): number {
  if (progress <= 0.1 || progress >= 0.95) return 0;
  if (progress < 0.2) return (progress - 0.1) / 0.1;
  if (progress > 0.9) return (0.95 - progress) / 0.05;
  return 1;
}

function clampProgress(progress: number) {
  return Math.min(1, Math.max(0, progress));
}

function waveHead(progress: number) {
  return WAVE_CAP + clampProgress(progress) * (WAVE_WIDTH - WAVE_CAP * 2);
}

function waveClipWidth(progress: number) {
  return clampProgress(progress) <= 0 ? 0 : waveHead(progress);
}

/**
 * One long sine path. It starts a wavelength before the bar so the clipped
 * left edge is always an interior cut, and overscans on the right so a full
 * wavelength of CSS translation never runs out of wave.
 */
function wavePath(progress: number): string {
  const amplitude = WAVE_AMPLITUDE * waveAmplitude(progress);
  const start = -WAVELENGTH;
  const end = WAVE_WIDTH + WAVE_OVERSCAN;
  if (amplitude <= 0) return `M ${start} ${WAVE_CENTER} L ${end} ${WAVE_CENTER}`;

  const y = (x: number) => WAVE_CENTER + amplitude * Math.sin(FREQUENCY * x);
  let d = `M ${start} ${y(start).toFixed(2)}`;
  for (let x = start + WAVE_SAMPLE_STEP; x < end; x += WAVE_SAMPLE_STEP) {
    d += ` L ${x.toFixed(2)} ${y(x).toFixed(2)}`;
  }
  return `${d} L ${end.toFixed(2)} ${y(end).toFixed(2)}`;
}

/** The flat remainder, with the gap widened by both round caps. */
function trackPath(progress: number): string {
  const head = waveHead(progress);
  const active = head > WAVE_CAP;
  const gap = active ? Math.min(head - WAVE_CAP, WAVE_GAP) + WAVE_CAP * 2 : 0;
  const start = head + gap;
  const end = WAVE_WIDTH - WAVE_CAP;
  if (start >= end) return '';
  return `M ${start.toFixed(2)} ${WAVE_CENTER} L ${end} ${WAVE_CENTER}`;
}

const tasks = ref<Task[]>();

/*
 * MD3 animates a determinate indicator's value with
 * ProgressIndicatorDefaults.ProgressAnimationSpec: a critically damped spring
 * (dampingRatio = 1, stiffness = StiffnessVeryLow = 50, visibilityThreshold =
 * 1/1000). Chasing each poll with that spring gives the head the classic
 * "advance with resistance" feel instead of a stepped jump.
 */
const SPRING_OMEGA = Math.sqrt(50);
const SPRING_SETTLE = 1 / 1000;

interface HeadSpring {
  value: number;
  velocity: number;
  target: number;
}

const springs = new Map<number, HeadSpring>();
const displayed = ref<Record<number, number>>({});
const phaseClock = ref(0);

const motionQuery = window.matchMedia('(prefers-reduced-motion: reduce)');
const reducedMotion = ref(motionQuery.matches);

/** The head's current value; an id that has not been polled yet falls back. */
function displayProgress(task: Task): number {
  const current = displayed.value[task.id];
  if (current !== undefined) return current;
  return task.status.type === 'rendering' ? task.status.progress : 0;
}

/** Phase of the travelling wave, 0–1 over one wavelength per second. */
function wavePhase(): number {
  return reducedMotion.value ? 0 : (phaseClock.value % 1000) / 1000;
}

function waveShift(): number {
  return -WAVELENGTH * wavePhase();
}

/** The tail cap's centreline exactly where the wave crosses the clipped head. */
function waveTailY(progress: number): number {
  const amplitude = WAVE_AMPLITUDE * waveAmplitude(progress);
  return WAVE_CENTER + amplitude * Math.sin(FREQUENCY * waveHead(progress) + Math.PI * 2 * wavePhase());
}

function stepSpring(spring: HeadSpring, dt: number) {
  // Critically damped closed form: d(t) = (d0 + c·t)e^(−ωt), c = v0 + ω·d0.
  const d = spring.value - spring.target;
  const c = spring.velocity + SPRING_OMEGA * d;
  const decay = Math.exp(-SPRING_OMEGA * dt);
  spring.value = spring.target + (d + c * dt) * decay;
  spring.velocity = (c - SPRING_OMEGA * (d + c * dt)) * decay;
  if (
    Math.abs(spring.value - spring.target) < SPRING_SETTLE &&
    Math.abs(spring.velocity) < SPRING_SETTLE * SPRING_OMEGA
  ) {
    spring.value = spring.target;
    spring.velocity = 0;
  }
}

let frameRequest: number | undefined;
let lastFrameTime = 0;

function syncLoop(rendering: boolean) {
  const wanted = rendering && !reducedMotion.value;
  if (wanted && frameRequest === undefined) {
    lastFrameTime = performance.now();
    frameRequest = requestAnimationFrame(stepFrame);
  } else if (!wanted && frameRequest !== undefined) {
    cancelAnimationFrame(frameRequest);
    frameRequest = undefined;
  }
}

function stepFrame(now: number) {
  frameRequest = undefined;
  const dt = Math.min(0.064, (now - lastFrameTime) / 1000);
  lastFrameTime = now;
  phaseClock.value = now;
  let rendering = false;
  for (const task of tasks.value ?? []) {
    if (task.status.type !== 'rendering') continue;
    rendering = true;
    const spring = springs.get(task.id);
    if (!spring) continue;
    stepSpring(spring, dt);
    displayed.value[task.id] = spring.value;
  }
  if (!rendering || reducedMotion.value) return;
  frameRequest = requestAnimationFrame(stepFrame);
}

/** Adopts each polled progress value as the springs' new target. */
function syncSprings() {
  const renderingIds = new Set<number>();
  for (const task of tasks.value ?? []) {
    if (task.status.type !== 'rendering') continue;
    renderingIds.add(task.id);
    const target = task.status.progress;
    const spring = springs.get(task.id);
    if (!spring) {
      // Compose starts a newly shown indicator at its value, not from zero.
      springs.set(task.id, { value: target, velocity: 0, target });
      displayed.value[task.id] = target;
    } else {
      spring.target = target;
      if (reducedMotion.value) {
        spring.value = target;
        spring.velocity = 0;
        displayed.value[task.id] = target;
      }
    }
  }
  for (const id of springs.keys()) {
    if (renderingIds.has(id)) continue;
    springs.delete(id);
    delete displayed.value[id];
  }
  syncLoop(renderingIds.size > 0);
}

function onMotionPreferenceChange() {
  reducedMotion.value = motionQuery.matches;
  syncSprings();
}

motionQuery.addEventListener('change', onMotionPreferenceChange);

const lastStatus = new Map<number, string>();
watch(tasks, (list) => {
  for (const task of list ?? []) {
    const previous = lastStatus.get(task.id);
    lastStatus.set(task.id, task.status.type);
    if (!previous || previous === task.status.type) continue;
    if (['done', 'failed', 'canceled'].includes(task.status.type)) {
      announce(`${task.name} · ${t(`status-chip.${task.status.type}`)}`);
    }
  }
});

const ACTIVE_STATUSES = ['pending', 'loading', 'mixing', 'saving', 'rendering'];
const POLL_ACTIVE_MS = 300;
const POLL_IDLE_MS = 2000;

async function updateList() {
  tasks.value = await invoke<Task[]>('get_tasks');
  syncSprings();
}

await updateList();

// Adaptive polling: a fixed interval can stack calls when IPC is slower than the tick,
// so chain the next tick only after the previous one settles.
let stopped = false;
let pollTimer: ReturnType<typeof setTimeout> | undefined;

function scheduleNextPoll() {
  if (stopped) return;
  const busy = tasks.value?.some((task) => ACTIVE_STATUSES.includes(task.status.type)) ?? false;
  pollTimer = setTimeout(poll, busy ? POLL_ACTIVE_MS : POLL_IDLE_MS);
}

async function poll() {
  try {
    await updateList();
  } catch (e) {
    console.error('Failed to refresh tasks:', e);
  }
  scheduleNextPoll();
}

scheduleNextPoll();

onUnmounted(() => {
  stopped = true;
  if (pollTimer !== undefined) clearTimeout(pollTimer);
  motionQuery.removeEventListener('change', onMotionPreferenceChange);
  if (frameRequest !== undefined) cancelAnimationFrame(frameRequest);
});

function formatDuration(seconds: number) {
  const duration = moment.duration(Math.ceil(seconds), 'seconds');
  const hours = Math.floor(duration.asHours());
  const minutes = duration.minutes();
  const secs = duration.seconds();
  if (hours > 0) return `${hours}h ${minutes}m ${secs}s`;
  if (minutes > 0) return `${minutes}m ${secs}s`;
  if (secs > 0) return `${secs}s`;
  return '';
}

function describeStatus(status: TaskStatus): string {
  switch (status.type) {
    case 'pending': return t('status.pending');
    case 'loading': return t('status.loading');
    case 'mixing': return t('status.mixing');
    case 'saving': return t('status.saving');
    case 'rendering': {
      const progressDisplay = status.progress;
      return t('status.rendering', {
        progress: progressDisplay,
        estimate: status.estimate ? formatDuration(status.estimate) : '',
        fps: status.encoder_fps,
      });
    }
    case 'done': return t('status.done', { duration: status.duration ? formatDuration(status.duration) : '' });
    case 'canceled': return t('status.canceled');
    case 'failed': return t('status.failed');
  }
}

const logOpen = ref(false), logTask = ref<Task | null>(null);

/* A desktop build reveals the file in the file manager. The Android backend has no
   such command and a finished task's output is a MediaStore URI, so there the same
   gesture opens the video (or the gallery) instead of reporting a missing command. */
async function showInFolder(output: string) {
  try {
    await invoke('show_in_folder', { path: output });
    return;
  } catch {
    /* fall through */
  }
  try {
    await invoke('view_video', { uri: output });
  } catch (e) {
    toastError(e);
  }
}

async function showFolder() {
  try {
    await invoke('show_folder', { path: getOutputPathArg() });
    return;
  } catch {
    /* fall through */
  }
  try {
    await invoke('view_video', { uri: null });
  } catch (e) {
    toastError(e);
  }
}

function showOutput(task: Task) {
  logTask.value = task;
  logOpen.value = true;
}

</script>

<template>
  <div class="tasks-container">
    <!-- Header -->
    <div class="tasks-header">
      <h1 class="tasks-title md3-headline">{{ t('output') }}</h1>
      <mdui-button variant="tonal" @click="showFolder()">
        <mdui-icon-folder-open--outlined slot="icon"></mdui-icon-folder-open--outlined>
        {{ t('show-in-folder') }}
      </mdui-button>
    </div>

    <!-- Empty state -->
    <div v-if="!tasks || !tasks.length" class="empty-state">
      <mdui-icon-inbox--outlined class="empty-icon"></mdui-icon-inbox--outlined>
      <p class="md3-body">{{ t('empty') }}</p>
    </div>

    <!-- Task list -->
    <div v-else class="task-list">
      <mdui-card
        v-for="task in tasks"
        :key="task.id"
        variant="filled"
        class="task-card">
        <div class="task-info">
          <h3 class="task-name" :title="task.name">{{ task.name }}</h3>
          <p class="task-path" :title="task.path">{{ task.path }}</p>

          <div v-if="task.status.type === 'rendering'" class="wave-progress">
            <svg
              viewBox="0 0 240 16"
              preserveAspectRatio="none"
              role="progressbar"
              aria-valuemin="0"
              aria-valuemax="100"
              :aria-valuenow="Math.round(task.status.progress * 100)"
              :aria-label="t('detail.progress')">
              <defs>
                <clipPath :id="`wave-clip-${task.id}`">
                  <rect
                    x="0"
                    y="0"
                    :width="waveClipWidth(displayProgress(task))"
                    height="16"></rect>
                </clipPath>
              </defs>
              <path class="wave-track" :d="trackPath(displayProgress(task))"></path>
              <g :clip-path="`url(#wave-clip-${task.id})`">
                <g
                  class="wave-flow"
                  :style="{ transform: `translateX(${waveShift()}px)` }">
                  <path class="wave-fill" :d="wavePath(displayProgress(task))"></path>
                </g>
              </g>
              <circle
                class="wave-tail"
                :cx="waveHead(displayProgress(task))"
                :cy="waveTailY(displayProgress(task))"
                r="2"
                :style="{ opacity: displayProgress(task) > 0 ? 1 : 0 }"></circle>
            </svg>
          </div>

          <div class="task-controls">
            <mdui-icon-pause class="control-glyph"></mdui-icon-pause>
            <mdui-tooltip
              v-if="['loading', 'mixing', 'saving', 'rendering', 'pending'].includes(task.status.type)"
              :content="t('cancel')">
              <mdui-button-icon class="control-action" @click="invoke('cancel_task', { id: task.id })">
                <mdui-icon-cancel></mdui-icon-cancel>
                <span class="md-sr-only">{{ t('cancel') }}</span>
              </mdui-button-icon>
            </mdui-tooltip>
            <template v-else-if="task.status.type === 'done' || task.status.type === 'failed'">
              <mdui-tooltip :content="t('show-log')">
                <mdui-button-icon class="control-action" @click="showOutput(task)">
                  <mdui-icon-description--outlined></mdui-icon-description--outlined>
                  <span class="md-sr-only">{{ t('show-log') }}</span>
                </mdui-button-icon>
              </mdui-tooltip>
              <mdui-tooltip v-if="task.status.type === 'done'" :content="t('show-in-folder')">
                <mdui-button-icon class="control-action" @click="showInFolder(task.output)">
                  <mdui-icon-folder-open--outlined></mdui-icon-folder-open--outlined>
                  <span class="md-sr-only">{{ t('show-in-folder') }}</span>
                </mdui-button-icon>
              </mdui-tooltip>
            </template>
            <div class="task-status">
              <span class="status-text">{{ describeStatus(task.status) }}</span>
            </div>
          </div>
        </div>

        <div class="task-cover">
          <div
            class="cover-image"
            :style="{ backgroundImage: 'url(' + convertFileSrc(task.cover) + ')' }"></div>
        </div>
      </mdui-card>
    </div>

    <LogWindow
      :open="logOpen"
      :task="logTask"
      @close="logOpen = false" />
  </div>
</template>

<style scoped lang="scss">
@use './styles/breakpoints' as bp;
@use './styles/motion' as mo;

$task-card-bg: #222;

.tasks-container {
  display: flex;
  flex-direction: column;
  height: 100%;
  width: 100%;
  max-width: 960px;
  margin: 0 auto;
  padding: 24px;
}

/* ===== Header ===== */
.tasks-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 20px;
  flex-shrink: 0;
}

.tasks-title {
  color: rgb(var(--mdui-color-on-surface));
  margin: 0;
}

/* ===== Empty State ===== */
.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  flex: 1;
  gap: 16px;
}

.empty-icon {
  font-size: 4rem;
  color: rgb(var(--mdui-color-outline));
}

/* ===== Task List ===== */
.task-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
  flex: 1;
  overflow-y: auto;
  padding: 2px;
}

.task-card {
  display: flex;
  flex-direction: row;
  min-height: 132px;
  flex-shrink: 0;
  background: $task-card-bg;
  color: #fff;
  @include mo.spatial((transform, box-shadow));

  @include mo.enter-rise(14px);
  @include mo.stagger(10, 45ms, 40ms);
}

.task-card:hover {
  transform: translateY(-2px);
  box-shadow: var(--mdui-elevation-level2);
}

.task-info {
  width: 64%;
  padding: 16px 20px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
  position: relative;
  z-index: 1;
}

.task-name {
  font-size: 24px;
  font-weight: 500;
  line-height: 1.3;
  color: #fff;
  margin: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  min-width: 0;
}

.task-path {
  font-size: 15px;
  line-height: 1.4;
  color: rgba(255, 255, 255, 0.62);
  margin: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.task-status {
  display: flex;
  align-items: center;
  gap: 8px;
  flex: 1;
  min-width: 0;
  margin-left: 2px;
}

.status-text {
  font-size: 15px;
  line-height: 1.4;
  color: #fff;
  min-width: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.wave-progress {
  position: relative;
  width: 100%;
  max-width: 240px;
  height: 16px;
  margin-top: 8px;

  svg {
    display: block;
    width: 100%;
    height: 100%;
  }

  path {
    fill: none;
    stroke-linecap: round;
    stroke-linejoin: round;
    vector-effect: non-scaling-stroke;
  }
}

.wave-track {
  stroke: rgb(var(--mdui-color-secondary-container));
  stroke-width: 4;
}

.wave-fill {
  stroke: rgb(var(--mdui-color-primary));
  stroke-width: 4;
}

.wave-flow {
  will-change: transform;
}

/* The tail cap is positioned per frame in stepFrame; this only sets its paint. */
.wave-tail {
  fill: rgb(var(--mdui-color-primary));
}

.task-controls {
  display: flex;
  align-items: center;
  gap: 18px;
  min-width: 0;
  margin-top: 14px;
  flex-wrap: nowrap;
}

.control-glyph {
  width: 24px;
  height: 24px;
  font-size: 26px;
  color: rgba(255, 255, 255, 0.32);
  pointer-events: none;

  path {
    fill: currentColor;
  }
}

.control-action {
  width: 34px;
  height: 34px;
  color: rgba(255, 255, 255, 0.92);
}

.task-cover {
  width: 36%;
  flex-shrink: 0;
  position: relative;
  background-color: #101010;
}

.cover-image {
  position: absolute;
  inset: 0;
  background-position: center;
  background-repeat: no-repeat;
  background-size: cover;
}

/* A short blend at the seam with the info panel only — the artwork itself stays clear. */
.task-cover::after {
  content: '';
  position: absolute;
  inset: 0;
  background: linear-gradient(90deg, $task-card-bg 0%, rgba($task-card-bg, 0) 12%);
}

/* ===== Responsive ===== */
@include bp.compact {
  .tasks-container { padding: 16px; }
  .task-card { flex-direction: column; }
  .task-info { width: 100%; }
  .task-cover { width: 100%; min-height: 140px; }
  .task-cover::after { background: linear-gradient(180deg, $task-card-bg 0%, rgba($task-card-bg, 0) 12%); }
}
</style>
