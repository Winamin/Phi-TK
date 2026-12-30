<i18n>
en:
  cp-loading: Loading screen preview
  cp-name: Chart name
  cp-charter: Charter
  cp-composer: Composer
  cp-illustrator: Illustrator
  cp-level: Level
  cp-tip: Tip
  cp-tip-placeholder: Leave empty to choose randomly
  cp-edit-hint: Enter to save · Esc to cancel
  cp-required: This field cannot be empty
zh-CN:
  cp-loading: 加载界面预览
  cp-name: 谱面名
  cp-charter: 谱师
  cp-composer: 曲师
  cp-illustrator: 画师
  cp-level: 难度
  cp-tip: Tip
  cp-tip-placeholder: 留空则随机选择
  cp-edit-hint: Enter 保存 · Esc 取消
  cp-required: 这一项不能为空
</i18n>

<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';
import gsap from 'gsap';
import { prefersReducedMotion } from '../a11y';
import type { ChartInfo } from '../model';

/**
 * The loading-screen visualization: a fully drawn SVG of what the video's intro looks
 * like, with every text run editable in place.
 *
 * It is shared by the render flow's configure step and the batch list's expanded card —
 * both need to show (and tweak) the same scene, so the geometry and the inline editor
 * live here rather than in either view. Fields mutate `chartInfo` directly: the object is
 * owned by the caller, and both call sites need the edit to stick immediately.
 */
/**
 * `chartInfo` is a model rather than a plain prop: the inline editor writes straight back
 * into the object it was given, because both hosts keep editing the same chart record.
 */
const info = defineModel<ChartInfo>('chartInfo', { required: true });

const props = withDefaults(
  defineProps<{
    /** Illustration URL, already resolved through `convertFileSrc`. */
    coverUrl?: string | null;
    /** Overrides `chartInfo.aspectRatio` while the caller has an unparsed W:H pair. */
    aspect?: number;
    loading?: boolean;
    editable?: boolean;
  }>(),
  { coverUrl: null, aspect: undefined, loading: false, editable: true },
);

const { t } = useI18n();

type PreviewKey = 'name' | 'composer' | 'level' | 'charter' | 'illustrator' | 'tip';
type PreviewField = {
  id: string;
  key: PreviewKey;
  label: string;
  text: string;
  x: number;
  y: number;
  size: number;
  width: number;
  anchor?: 'middle';
  dark?: boolean;
};

const rootEl = ref<HTMLElement>();
const svgEl = ref<SVGSVGElement>();
/** Measured box of the host container, used to fit the scene inside it. */
const box = ref({ width: 0, height: 0 });
let boxObserver: ResizeObserver | undefined;
const bounds = ref<Record<string, { x: number; y: number; width: number; height: number; size: number }>>({});

const previewHeight = computed(() => 1280 / (props.aspect ?? info.value.aspectRatio ?? 16 / 9));
const previewCardY = computed(() => previewHeight.value * 0.4 - 340.48 / 3.55 / 2);
const previewBrightness = computed(() => Math.min(1, (0.77 * (1 - (info.value.backgroundDim ?? 0.1))) / 0.9));
const previewAspect = computed(() => 1280 / previewHeight.value);

/* The scene keeps its own aspect and is centred in whatever box the host provides. Doing
   the fit here rather than with container queries keeps the component independent of the
   host's height chain — a host whose height comes from flexing an auto-height parent gives
   `height: 100%` nothing to resolve against. */
const sceneStyle = computed(() => {
  const { width, height } = box.value;
  const aspect = previewAspect.value;
  if (!width || !height) return { width: '100%', aspectRatio: String(aspect) };
  const w = Math.min(width, height * aspect);
  return { width: `${w}px`, height: `${w / aspect}px` };
});

const fields = computed<PreviewField[]>(() => {
  const chart = info.value,
    height = previewHeight.value,
    y = previewCardY.value,
    cardHeight = 340.48 / 3.55,
    level = chart.level.trim().split(/\s+/);
  return [
    { id: 'name', key: 'name', label: 'cp-name', text: chart.name, x: 124.98, y: y + cardHeight * 0.35, size: 38, width: 294.91 },
    { id: 'composer', key: 'composer', label: 'cp-composer', text: chart.composer, x: 127.44, y: y + cardHeight * 0.74, size: 19, width: 256 },
    {
      id: 'level-number',
      key: 'level',
      label: 'cp-level',
      text: level[level.length - 1]?.match(/[0-9?][0-9?.]*/)?.[0] ?? '?',
      x: 502,
      y: y + cardHeight * 0.4,
      size: 47,
      width: 88.47,
      anchor: 'middle',
      dark: true,
    },
    { id: 'level-name', key: 'level', label: 'cp-level', text: level[0] || '?', x: 502, y: y + cardHeight * 0.74, size: 16, width: 78.64, anchor: 'middle', dark: true },
    { id: 'charter', key: 'charter', label: 'cp-charter', text: chart.charter, x: 163.78, y: y + cardHeight * 1.32 + height / 44 + 22, size: 22, width: 371.2 },
    { id: 'illustrator', key: 'illustrator', label: 'cp-illustrator', text: chart.illustrator, x: 142.66, y: y + cardHeight * 1.32 + 56.52 + height / 44 + 22, size: 22, width: 371.2 },
    { id: 'tip', key: 'tip', label: 'cp-tip', text: chart.tip || 'Tip: 请输入文本.txt', x: 67.2, y: height * 0.94 - 14, size: 25, width: 960 },
  ];
});

/* SVG text has no box model, so each run is measured once per change: the outline that
   marks it editable, and the font size that keeps it inside the space the game reserves,
   both come from the rendered glyphs. */
function measure() {
  const next: typeof bounds.value = {};
  for (const field of fields.value) {
    const text = svgEl.value?.querySelector<SVGTextElement>(`[data-preview-text="${field.id}"]`);
    if (!text) continue;
    text.setAttribute('font-size', String(field.size));
    const width = text.getComputedTextLength();
    const size = width > field.width ? (field.size * field.width) / width : field.size;
    text.setAttribute('font-size', String(size));
    const box = text.getBBox();
    const padding = field.id === 'name' ? 5 : 4;
    next[field.id] = {
      x: box.x - padding,
      y: box.y - padding,
      width: Math.max(box.width, 24) + padding * 2,
      height: box.height + padding * 2,
      size,
    };
  }
  bounds.value = next;
}

/* ===== Inline editor =====
   Clicking a run morphs a real <input> from the run's on-screen rect to the middle of the
   window. Solving it that way keeps the edit anchored where the user clicked, and the
   input stays a normal focusable control instead of a contenteditable SVG node. */
const editingKey = ref<PreviewKey | null>(null);
const editorValue = ref('');
const editorFocused = ref(false);
const editorEl = ref<HTMLDivElement>();
const inputEl = ref<HTMLInputElement>();
let editorSource: SVGGraphicsElement | null = null;
let editorOriginal: string | null = null;
let editorClosing = false;
let editorMotion: gsap.core.Tween | undefined;

const required = computed(() => editingKey.value !== null && ['name', 'level', 'charter'].includes(editingKey.value));
const labels: Record<PreviewKey, string> = {
  name: 'cp-name', composer: 'cp-composer', level: 'cp-level',
  charter: 'cp-charter', illustrator: 'cp-illustrator', tip: 'cp-tip',
};
const editorDuration = () => (prefersReducedMotion() ? 0 : 0.4);

watch(editorValue, (value) => {
  if (editingKey.value && !editorClosing) writeField(editingKey.value, value);
  inputEl.value?.setCustomValidity('');
});

function writeField(key: PreviewKey, value: string | null) {
  if (key === 'tip') info.value.tip = value || null;
  else info.value[key] = value ?? '';
}

function sourceRect(source: SVGGraphicsElement) {
  const rect = source.getBoundingClientRect();
  const text = source.querySelector('text');
  const scale = (svgEl.value?.getBoundingClientRect().width ?? 1280) / 1280;
  return {
    left: rect.left,
    top: rect.top,
    width: Math.max(rect.width, 24),
    height: rect.height,
    fontSize: Number(text?.getAttribute('font-size') ?? 22) * scale,
  };
}

async function edit(key: PreviewKey, source: SVGGraphicsElement) {
  if (!props.editable || editingKey.value) return;
  editorSource = source;
  editorOriginal = info.value[key];
  editorValue.value = info.value[key] ?? '';
  editingKey.value = key;
  editorClosing = false;
  const rect = sourceRect(source);
  await nextTick();
  if (!editorEl.value || !inputEl.value) return;
  gsap.set(editorEl.value, { ...rect, borderRadius: 0 });
  inputEl.value.focus({ preventScroll: true });
  inputEl.value.select();
  editorFocused.value = true;
  const width = Math.min(560, window.innerWidth - 48);
  editorMotion = gsap.to(editorEl.value, {
    left: (window.innerWidth - width) / 2,
    top: (window.innerHeight - 64) / 2,
    width,
    height: 64,
    fontSize: 24,
    borderRadius: 12,
    duration: editorDuration(),
    ease: 'power3.inOut',
  });
}

async function finish(save: boolean) {
  if (!editingKey.value || editorClosing) return;
  if (save && required.value && !editorValue.value.trim()) {
    inputEl.value?.setCustomValidity(t('cp-required'));
    inputEl.value?.reportValidity();
    return;
  }
  editorClosing = true;
  const key = editingKey.value;
  writeField(key, save ? editorValue.value : editorOriginal);
  editorValue.value = info.value[key] ?? '';
  editorFocused.value = false;
  inputEl.value?.blur();
  await nextTick();
  measure();
  await nextTick();
  editorMotion?.kill();
  editorMotion = gsap.to(editorEl.value!, {
    ...(editorSource ? sourceRect(editorSource) : { opacity: 0 }),
    borderRadius: 0,
    duration: editorDuration(),
    ease: 'power3.inOut',
    onComplete: () => {
      editingKey.value = null;
      editorClosing = false;
      nextTick(() => editorSource?.focus({ preventScroll: true }));
    },
  });
}

/* The editor is a floating input, so the keys that commit it have to be caught globally —
   Enter/Esc belong to the field being edited, not to whatever has focus behind it. */
function onKeydown(e: KeyboardEvent) {
  if (!editingKey.value) return;
  if (e.isComposing) return;
  if (e.key === 'Enter' || e.key === 'Escape') {
    e.preventDefault();
    finish(e.key === 'Enter');
  } else if (e.key === 'Tab') {
    e.preventDefault();
    inputEl.value?.focus();
  }
}

watch(fields, async () => {
  await nextTick();
  measure();
});

onMounted(() => {
  document.fonts.ready.then(() => measure());
  window.addEventListener('keydown', onKeydown);
  if (rootEl.value) {
    boxObserver = new ResizeObserver(([entry]) => {
      const rect = entry.contentRect;
      box.value = { width: rect.width, height: rect.height };
    });
    boxObserver.observe(rootEl.value);
  }
});
onUnmounted(() => {
  window.removeEventListener('keydown', onKeydown);
  editorMotion?.kill();
  boxObserver?.disconnect();
});

/** Opens the editor for a field by key — used by callers validating their own form. */
function focusField(key: PreviewKey) {
  const source = svgEl.value?.querySelector<SVGGraphicsElement>(`[data-preview-key="${key}"]`);
  if (source) edit(key, source);
}

defineExpose({ focusField, isEditing: computed(() => editingKey.value !== null) });
</script>

<template>
  <div ref="rootEl" class="chart-preview">
    <div class="loading-preview" :style="sceneStyle">
      <svg ref="svgEl" :viewBox="`0 0 1280 ${previewHeight}`" :aria-label="t('cp-loading')">
        <defs>
          <filter id="loading-background" x="-50%" y="-50%" width="200%" height="200%" color-interpolation-filters="sRGB">
            <feGaussianBlur stdDeviation="50" />
            <feComponentTransfer>
              <feFuncR type="linear" :slope="previewBrightness" />
              <feFuncG type="linear" :slope="previewBrightness" />
              <feFuncB type="linear" :slope="previewBrightness" />
            </feComponentTransfer>
          </filter>
          <clipPath id="loading-illustration">
            <polygon
              :points="`646.69,${previewHeight * (0.5 - 1 / 17) - 170.24} 1208.84,${previewHeight * (0.5 - 1 / 17) - 170.24} 1119.7,${previewHeight * (0.5 - 1 / 17) + 170.24} 557.55,${previewHeight * (0.5 - 1 / 17) + 170.24}`" />
          </clipPath>
        </defs>
        <rect width="1280" :height="previewHeight" fill="black" />
        <image
          v-if="coverUrl"
          :href="coverUrl"
          x="-80"
          y="-80"
          width="1440"
          :height="previewHeight + 160"
          preserveAspectRatio="xMidYMid slice"
          filter="url(#loading-background)" />
        <image
          v-if="coverUrl"
          :href="coverUrl"
          x="557.55"
          :y="previewHeight * (0.5 - 1 / 17) - 170.24"
          width="651.29"
          height="340.48"
          preserveAspectRatio="xMidYMid slice"
          clip-path="url(#loading-illustration)" />
        <polygon
          :points="`108.31,${previewCardY} 574.72,${previewCardY} 549.61,${previewCardY + 95.91} 83.2,${previewCardY + 95.91}`"
          fill="black"
          fill-opacity="0.6" />
        <polygon :points="`466.19,${previewCardY - 3.84} 561.91,${previewCardY - 3.84} 534.79,${previewCardY + 99.75} 439.07,${previewCardY + 99.75}`" fill="white" />
        <text x="163.78" :y="previewCardY + 95.91 * 1.32 + 12" class="preview-credit-label">Chart</text>
        <text x="143.94" :y="previewCardY + 95.91 * 1.32 + 68.52" class="preview-credit-label">Illustration</text>
        <g
          v-for="field in fields"
          :key="field.id"
          class="preview-field"
          :class="{ 'is-dark': field.dark, 'is-editing': editingKey === field.key }"
          :data-preview-key="field.key"
          role="button"
          tabindex="0"
          :aria-label="`${t(field.label)}: ${info[field.key] || (field.key === 'tip' ? t('cp-tip-placeholder') : '')}`"
          @click="edit(field.key, $event.currentTarget as SVGGraphicsElement)"
          @keydown.enter.prevent.stop="edit(field.key, $event.currentTarget as SVGGraphicsElement)"
          @keydown.space.prevent.stop="edit(field.key, $event.currentTarget as SVGGraphicsElement)">
          <title>{{ t(field.label) }}{{ field.key === 'tip' ? ' · ' + t('cp-tip-placeholder') : '' }}</title>
          <rect
            v-if="bounds[field.id]"
            :x="bounds[field.id].x"
            :y="bounds[field.id].y"
            :width="bounds[field.id].width"
            :height="bounds[field.id].height"
            :stroke-width="field.id === 'name' ? 3 : 1" />
          <text
            :data-preview-text="field.id"
            :x="field.x"
            :y="field.y"
            :font-size="bounds[field.id]?.size ?? field.size"
            :text-anchor="field.anchor ?? 'start'"
            dominant-baseline="middle">
            {{ field.text || t(field.label) }}
          </text>
        </g>
        <text x="1193.6" :y="previewHeight * 0.9325" text-anchor="end" font-size="22" fill="white">Loading...</text>
      </svg>
      <mdui-circular-progress v-if="loading" class="illustration-spinner"></mdui-circular-progress>
    </div>

    <Teleport to="body">
      <div
        v-if="editingKey"
        class="preview-edit-layer"
        :class="{ 'is-focused': editorFocused }"
        role="dialog"
        aria-modal="true"
        :aria-label="t(labels[editingKey])"
        v-focus-trap="true">
        <div class="preview-edit-backdrop" @click="finish(true)"></div>
        <div ref="editorEl" class="preview-editor" :class="{ 'is-dark': editingKey === 'level' }">
          <label for="loading-preview-input" class="preview-editor-label">{{ t(labels[editingKey]) }}</label>
          <input
            id="loading-preview-input"
            ref="inputEl"
            v-model="editorValue"
            :required="required"
            :placeholder="editingKey === 'tip' ? t('cp-tip-placeholder') : ''"
            autocomplete="off" />
          <span class="preview-editor-hint">{{ t('cp-edit-hint') }}</span>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<style scoped lang="scss">
@use '../styles/motion' as mo;

/* The scene is drawn in a fixed 1280-wide coordinate space, so the box has to keep that
   ratio while fitting whichever area hosts it — container units let it shrink to the
   shorter of the two constraints without measuring anything in JS. */
/* Fills its host's padding box, which means the host has to be positioned. That is the
   only fill that works in both hosts: one gets its height from a fixed panel, the other
   from flexing a page that has no definite height to resolve a percentage against. */
.chart-preview {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: center;
  min-width: 0;
  min-height: 0;
}

.loading-preview {
  position: relative;
  overflow: hidden;
  background-color: #000;
}

.loading-preview svg {
  display: block;
  width: 100%;
  height: 100%;
  font-family: 'HarmonyOS Sans', system-ui, sans-serif;
}

.preview-credit-label {
  fill: white;
  font-size: 14px;
}

.preview-field {
  color: white;
  cursor: text;
  outline: none;
  @include mo.effects(opacity, fast);
}

.preview-field.is-dark { color: black; }
.preview-field.is-editing { opacity: 0; }

.preview-field text { fill: currentColor; }

.preview-field rect {
  fill: transparent;
  stroke: currentColor;
  @include mo.effects(fill, fast);
}

.preview-field:hover rect,
.preview-field:focus-visible rect {
  fill: rgba(255, 255, 255, 0.2);
  stroke-width: 3;
}

.preview-field.is-dark:hover rect,
.preview-field.is-dark:focus-visible rect {
  fill: rgba(0, 0, 0, 0.12);
}

.illustration-spinner {
  position: absolute;
  top: 50%;
  left: 69%;
  width: 32px;
  height: 32px;
  transform: translate(-50%, -50%);
}

/* ===== Inline editor (teleported, so these are not clipped by the host layout) ===== */
.preview-edit-layer {
  position: fixed;
  inset: 0;
  z-index: 100;
}

.preview-edit-backdrop {
  position: absolute;
  inset: 0;
  background-color: rgba(var(--mdui-color-scrim), 0);
  backdrop-filter: blur(0);
  @include mo.effects((background-color, backdrop-filter), fast);
}

.is-focused .preview-edit-backdrop {
  background-color: rgba(var(--mdui-color-scrim), 0.35);
  backdrop-filter: blur(12px);
}

.preview-editor {
  position: fixed;
  color: #fff;
  border: 1px solid currentColor;
  background-color: rgba(0, 0, 0, 0.6);
  font-family: 'HarmonyOS Sans', system-ui, sans-serif;
}

.preview-editor.is-dark {
  color: #000;
  background-color: #fff;
}

.preview-editor input {
  display: block;
  width: 100%;
  height: 100%;
  padding: 0 8px;
  border: 0;
  border-radius: inherit;
  outline: none;
  background-color: transparent;
  color: inherit;
  font: inherit;
}

.preview-editor input::placeholder {
  color: inherit;
  opacity: 0.55;
}

.preview-editor-label,
.preview-editor-hint {
  position: absolute;
  left: 0;
  color: #fff;
  font-family: 'HarmonyOS Sans', system-ui, sans-serif;
  font-size: var(--mdui-typescale-body-medium-size);
  white-space: nowrap;
  opacity: 0;
  @include mo.effects(opacity, fast);
}

.preview-editor-label { bottom: calc(100% + 12px); }
.preview-editor-hint { top: calc(100% + 12px); }

.is-focused .preview-editor-label,
.is-focused .preview-editor-hint {
  opacity: 1;
}
</style>
