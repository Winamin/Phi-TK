<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, useId } from 'vue';

const props = defineProps<{
  page: HTMLElement;
  index: number;
  count: number;
  duration: number;
}>();
const emit = defineEmits<{ finish: [] }>();
const viewport = ref<HTMLElement>();
const back = ref<HTMLElement>();
const shadow = ref<HTMLElement>();
const strips = ref<HTMLElement[]>([]);
const motionBlur = ref<SVGFEGaussianBlurElement>();
const motionFilterId = 'page-curl-motion-' + useId();
const SEGMENTS = 32;
const step = Math.PI / SEGMENTS;
const angles = Array.from({ length: SEGMENTS }, (_, i) => {
  const shade = (angle: number) => (0.42 * (1 - Math.abs(Math.cos(angle)))).toFixed(3);
  return {
    start: i * step,
    degrees: ((i + 0.5) * step * 180) / Math.PI,
    shadeStart: shade(i * step),
    shadeEnd: shade((i + 1) * step),
  };
});

let frame = 0;
let observer: ResizeObserver | undefined;
let originalClip = '';
let originalTransform = '';
let originalFilter = '';
let stopped = false;

function cleanup() {
  cancelAnimationFrame(frame);
  observer?.disconnect();
  document.removeEventListener('visibilitychange', onVisibilityChange);
  const page = props.page;
  page.style.clipPath = originalClip;
  page.style.transform = originalTransform;
  page.style.filter = originalFilter;
}

function finish() {
  if (stopped) return;
  stopped = true;
  cleanup();
  emit('finish');
}

function onVisibilityChange() {
  if (document.hidden) finish();
}

onMounted(() => {
  const page = props.page;
  const stage = viewport.value;
  originalClip = page.style.clipPath;
  originalTransform = page.style.transform;
  originalFilter = page.style.filter;
  if (!stage || !back.value || !shadow.value || !motionBlur.value) return finish();
  const width = stage.clientWidth;
  const height = stage.clientHeight;
  if (!width || !height) return finish();
  const initialOffset = Math.min(3, props.index) * 8;
  const finalOffset = Math.min(3, props.count - props.index) * 8;
  const baseFilter = getComputedStyle(page).filter;
  const movingFilter = (baseFilter === 'none' ? '' : baseFilter + ' ') + 'url(#' + motionFilterId + ')';
  const spreadDistance = (props.count - props.index - 1) * 16;

  // Feed the whole live card rightwards into a fixed half cylinder. Negative z
  // turns its leading edge behind the next card. The rear half paints below
  // that card so the folded paper cannot cover the newly revealed settings.
  function draw(progress: number, progressSpeed = 0) {
    const lift = Math.sin(Math.PI * progress);
    const spread = spreadDistance * lift;
    const feed = width * progress + initialOffset * (1 - progress) + spread;
    const radius = Math.min((Math.min(width * 0.085, 80) + (props.count - props.index - 1) * 4) * lift, feed / (Math.PI - 0.8));
    const bend = width - radius * 0.8;
    const flatWidth = Math.max(0, bend - feed);
    const cut = Math.max(0, Math.min(width, width - flatWidth));
    const y = -initialOffset * (1 - progress);
    page.style.transform = 'translate(' + feed + 'px, ' + y + 'px)';
    page.style.clipPath = 'inset(0 ' + cut + 'px 0 0)';

    // Horizontal shutter blur follows the card's actual speed in px/ms.
    // Both ends stay sharp, including after an interrupted turn.
    const speed = Math.abs(width - initialOffset + spreadDistance * Math.PI * Math.cos(Math.PI * progress)) * progressSpeed;
    const blur = Math.min(10, speed * 2.2);
    motionBlur.value!.setAttribute('stdDeviation', blur.toFixed(2) + ' ' + (blur * 0.06).toFixed(2));
    page.style.filter = blur > 0.05 ? movingFilter : originalFilter;

    const returned = Math.max(0, feed + radius * 0.8 - Math.PI * radius);
    back.value!.style.width = returned + 'px';
    back.value!.style.transform = 'translate3d(' + (bend - returned + finalOffset * progress) + 'px, ' + -finalOffset * progress + 'px, ' + -2 * radius + 'px)';
    back.value!.style.opacity = returned > 0.5 ? '1' : '0';
    shadow.value!.style.left = feed - 22 + 'px';
    shadow.value!.style.top = y + 'px';
    shadow.value!.style.opacity = String(lift * 0.25);
    shadow.value!.style.visibility = flatWidth > 0 ? 'visible' : 'hidden';

    const stripWidth = 2 * radius * Math.sin(step / 2) + 0.35;
    angles.forEach((angle, i) => {
      const strip = strips.value[i];
      const x = bend + radius * Math.sin(angle.start);
      const z = -radius * (1 - Math.cos(angle.start));
      strip.style.width = stripWidth + 'px';
      strip.style.transform = 'translate3d(' + x + 'px, ' + y + 'px, ' + z + 'px) rotateY(' + angle.degrees + 'deg)';
      strip.style.opacity = radius > 0.1 ? '1' : '0';
    });
  }

  draw(0);
  let start: number | undefined;
  function tick(time: number) {
    if (stopped) return;
    start ??= time;
    const elapsed = Math.min(1, (time - start) / props.duration);
    draw((1 - Math.cos(Math.PI * elapsed)) / 2, (Math.PI * Math.sin(Math.PI * elapsed)) / (2 * props.duration));
    if (elapsed < 1) frame = requestAnimationFrame(tick);
    else finish();
  }
  frame = requestAnimationFrame(tick);
  observer = new ResizeObserver(() => {
    if (stage.clientWidth !== width || stage.clientHeight !== height) finish();
  });
  observer.observe(stage);
  document.addEventListener('visibilitychange', onVisibilityChange);
});

onBeforeUnmount(() => {
  stopped = true;
  cleanup();
});
</script>

<template>
  <div class="page-curl" aria-hidden="true" inert>
    <svg class="curl-filters" xmlns="http://www.w3.org/2000/svg" width="0" height="0">
      <defs>
        <filter :id="motionFilterId" x="-20%" y="-2%" width="140%" height="104%" color-interpolation-filters="sRGB">
          <feGaussianBlur ref="motionBlur" stdDeviation="0 0" />
        </filter>
      </defs>
    </svg>
    <div ref="viewport" class="curl-rear" :style="{ zIndex: 450 - index }">
      <div ref="back" class="curl-back"></div>
    </div>
    <div class="curl-front" :style="{ zIndex: 600 + (count - index) * 2 + 1 }">
      <div ref="shadow" class="curl-shadow"></div>
    </div>
    <div
      v-for="(angle, segment) in angles"
      :key="segment"
      class="curl-slice"
      :class="segment < SEGMENTS / 2 ? 'is-front' : 'is-rear'"
      :style="{ zIndex: segment < SEGMENTS / 2 ? 600 + (count - index) * 2 + 1 : 450 - index }">
      <div ref="strips" class="curl-strip" :style="{ '--curl-shade-start': angle.shadeStart, '--curl-shade-end': angle.shadeEnd }"></div>
    </div>
  </div>
</template>

<style scoped>
.page-curl {
  /* These two layers must paint on opposite sides of the destination card. */
  display: contents;
  pointer-events: none;
}

.curl-filters {
  position: absolute;
  pointer-events: none;
}

.curl-front,
.curl-rear,
.curl-slice {
  position: absolute;
  inset: 0;
  pointer-events: none;
  perspective: 2200px;
  perspective-origin: right center;
}

.curl-back,
.curl-strip {
  position: absolute;
  top: 0;
  bottom: 0;
  left: 0;
  transform-origin: left center;
  background-color: rgb(var(--mdui-color-surface));
  border-block: 1px solid rgba(var(--mdui-color-on-surface), 0.38);
  will-change: transform;
}

.curl-back {
  border: 1px solid rgba(var(--mdui-color-on-surface), 0.38);
  border-radius: var(--mdui-shape-corner-extra-large);
  box-shadow: var(--mdui-elevation-level1);
}

.curl-strip {
  background-image: linear-gradient(90deg, rgba(0, 0, 0, var(--curl-shade-start)), rgba(0, 0, 0, var(--curl-shade-end)));
}

.curl-shadow {
  position: absolute;
  bottom: 0;
  width: 24px;
  background: linear-gradient(90deg, transparent, rgba(0, 0, 0, 0.5));
  filter: blur(5px);
}
</style>
