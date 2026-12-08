<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue';

defineProps<{ label: string }>();

const RULE_FADE = 4;
const LIFT = 6;
const BLUR = 2.5;

const root = ref<HTMLElement>();
const leaves = ref<HTMLElement>();

const above = ref('');
const current = ref('');
const progress = ref(0);
const travel = ref(0);
const offsetX = ref(0);
const headSize = ref(14);
const seatSize = ref(12);

let box: HTMLElement | null = null;
let card: HTMLElement | null = null;
let observer: ResizeObserver | null = null;
let hiddenTitle: HTMLElement | null = null;
let rest = 21;
let rule = 17;

function clamp01(value: number): number {
  return value < 0 ? 0 : value > 1 ? 1 : value;
}

function measure() {
  if (!box) return;
  const title = box.querySelector<HTMLElement>('.section-title');
  const style = title ? getComputedStyle(title) : null;
  const border = style ? (parseFloat(style.borderTopWidth) || 0) : 1;
  const pad = style ? (parseFloat(style.paddingTop) || 0) : 16;
  rest = (parseFloat(getComputedStyle(box).paddingTop) || 0) + border + pad;
  rule = border + pad;
  headSize.value = style ? parseFloat(style.fontSize) || headSize.value : headSize.value;
  seatSize.value = root.value ? parseFloat(getComputedStyle(root.value).fontSize) || seatSize.value : seatSize.value;
}

function read() {
  if (!box) return;

  const fold = box.getBoundingClientRect().top;
  const leaf = leaves.value?.getBoundingClientRect();
  const seat = (leaf?.top ?? fold) - fold;
  const seatLeft = leaf?.left ?? 0;

  const entries: { text: string; title: HTMLElement; top: number; left: number }[] = [];
  for (const section of box.querySelectorAll<HTMLElement>('.settings-section')) {
    if (!section.offsetParent) continue;
    const title = section.querySelector<HTMLElement>('.section-title');
    if (!title) continue;
    const text = title.textContent?.trim() ?? '';
    if (!text) continue;
    const rect = title.getBoundingClientRect();
    entries.push({ text, title, top: rect.top - fold + rule, left: rect.left });
  }

  let index = -1;
  entries.forEach((entry, i) => { if (entry.top <= rest) index = i; });
  const next = entries[index >= 0 ? index : 0];
  const span = seat < 0 ? rest - seat : 0;
  const p = next && index >= 0 && span > 0 ? clamp01((rest - next.top) / span) : 0;

  travel.value = span;
  offsetX.value = (next?.left ?? seatLeft) - seatLeft;
  progress.value = p;
  above.value = p < 1 ? (entries[index - 1]?.text ?? '') : '';
  current.value = next?.text ?? '';

  const hide = p > 0 ? (next?.title ?? null) : null;
  if (hiddenTitle !== hide) {
    hiddenTitle?.style.removeProperty('color');
    hiddenTitle = hide;
  }
  hiddenTitle?.style.setProperty('color', 'transparent');

  const pad = parseFloat(getComputedStyle(box).paddingTop) || RULE_FADE;
  for (const entry of entries) {
    const alpha = entry === next && p > 0 ? 0 : clamp01((entry.top - rule) / Math.max(RULE_FADE, pad));
    if (alpha < 1) entry.title.style.setProperty('--crumb-fade', String(alpha));
    else if (entry.title.style.getPropertyValue('--crumb-fade')) entry.title.style.removeProperty('--crumb-fade');
  }

  card?.style.setProperty('--crumb-rule', String(p <= 0 ? 0 : 1 - clamp01(p / 0.22)));
}

onMounted(() => {
  card = root.value?.closest<HTMLElement>('.category-card') ?? null;
  box = card?.querySelector('.settings-scroll') ?? null;
  if (!box) return;
  measure();
  box.addEventListener('scroll', read, { passive: true });
  observer = new ResizeObserver(() => { measure(); read(); });
  observer.observe(box);
  for (const section of box.querySelectorAll('.settings-section')) observer.observe(section);
  read();
});

onBeforeUnmount(() => {
  box?.removeEventListener('scroll', read);
  observer?.disconnect();
  hiddenTitle?.style.removeProperty('color');
  card?.style.removeProperty('--crumb-rule');
});

const aboveStyle = computed(() => {
  const p = progress.value;
  return {
    opacity: String(1 - p),
    transform: `translateY(${-p * LIFT}px)`,
    filter: p > 0.004 ? `blur(${(p * BLUR).toFixed(2)}px)` : 'none',
  };
});

const currentStyle = computed(() => {
  const p = progress.value;
  if (p >= 0.985) return { fontSize: `${seatSize.value}px` };
  return {
    transform: `translate(${(1 - p) * offsetX.value}px, ${(1 - p) * travel.value}px)`,
    fontSize: `${headSize.value + (seatSize.value - headSize.value) * p}px`,
  };
});

const chevronStyle = computed(() => ({
  opacity: above.value || progress.value >= 0.5 ? '0.6' : '0',
}));
</script>

<template>
  <div ref="root" class="card-crumb">
    <span class="crumb-parent">{{ label }}</span>
    <mdui-icon-chevron-right class="crumb-chevron" :style="chevronStyle"></mdui-icon-chevron-right>
    <span ref="leaves" class="crumb-leaves">
      <span v-if="above" class="crumb-fly is-above" :style="aboveStyle" aria-hidden="true">{{ above }}</span>
      <span v-if="current && progress > 0" class="crumb-fly" :class="{ 'is-seated': progress >= 0.985 }" :style="currentStyle">{{ current }}</span>
    </span>
  </div>
</template>

<style scoped>
.card-crumb {
  display: flex;
  align-items: center;
  gap: 4px;
  min-height: 18px;
  font-size: var(--mdui-typescale-label-medium-size);
  letter-spacing: 0.01em;
  line-height: 1.4;
  overflow: visible;
}

.crumb-parent {
  color: rgb(var(--mdui-color-on-surface-variant));
  font-weight: 600;
}

.crumb-chevron {
  font-size: 14px;
  color: rgb(var(--mdui-color-on-surface-variant));
}

.crumb-leaves {
  position: relative;
  display: inline-block;
  height: 1.4em;
  min-width: 0;
}

.crumb-fly {
  position: absolute;
  inset-inline-start: 0;
  top: 0;
  white-space: nowrap;
  font-weight: 500;
  line-height: 1.4;
  color: rgb(var(--mdui-color-on-surface));
}

.crumb-fly:not(.is-seated) {
  will-change: transform, font-size;
}

.crumb-fly.is-seated {
  will-change: auto;
}
</style>
