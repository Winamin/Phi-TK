<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, useId } from 'vue';
import { advanceSpring } from '@/motion';

const props = withDefaults(
  defineProps<{
    page: HTMLElement;
    index: number;
    count: number;
    duration: number;
    delay?: number;
    direction?: 1 | -1;
    startOffset: { x: number; y: number };
    origin?: { side: 'top' | 'right'; x: number; y: number };
    fastForward?: boolean;
  }>(),
  {
    delay: 0,
    direction: 1,
    fastForward: false,
  },
);

const emit = defineEmits<{ finish: [] }>();

const root = ref<HTMLElement>();
const back = ref<HTMLElement>();
const creaseShadow = ref<HTMLElement>();
const edgeShadow = ref<HTMLElement>();
const strips = ref<HTMLElement[]>([]);
const motionBlur = ref<SVGFEGaussianBlurElement>();
const motionFilterId = 'page-curl-motion-' + useId();

const SEGMENTS = 32;
const BASE_STRIP_WIDTH = 16;
const FAN_STEP = 8;
const FAN_LAYERS = 3;
const step = Math.PI / SEGMENTS;

function clamp01(v: number): number {
  return v < 0 ? 0 : v > 1 ? 1 : v;
}

/**
 * Directional satin highlight + directional core shadow around the half cylinder.
 * Both vanish at theta = 0 so there is zero color step where the flat front card enters,
 * and settle to a subtle underside shadow at theta = pi to meet `.curl-back` seamlessly.
 */
function stripShading(angle: number) {
  const entryRamp = clamp01(angle / (0.12 * Math.PI));
  const spec =
    0.12 *
    Math.exp(-Math.pow((angle - 0.25 * Math.PI) / (0.15 * Math.PI), 2)) *
    entryRamp;

  const core =
    0.24 *
    Math.exp(-Math.pow((angle - 0.64 * Math.PI) / (0.27 * Math.PI), 2)) *
    clamp01((angle - 0.08 * Math.PI) / (0.28 * Math.PI));
  const underside = 0.06 * clamp01((angle - 0.55 * Math.PI) / (0.45 * Math.PI));
  const dark = Math.min(0.30, Math.max(core, underside));

  return {
    light: spec.toFixed(3),
    dark: dark.toFixed(3),
  };
}

const angles = Array.from({ length: SEGMENTS }, (_, i) => {
  const start = i * step;
  const end = (i + 1) * step;
  const s0 = stripShading(start);
  const s1 = stripShading(end);
  return {
    start,
    end,
    lightStart: s0.light,
    lightEnd: s1.light,
    darkStart: s0.dark,
    darkEnd: s1.dark,
  };
});

/**
 * Asymmetric flick-and-settle curve: launches briskly like a thumb turn,
 * then settles with a soft air-cushion deceleration.
 * C1 smooth at both ends (derivative = 0 at t = 0 and t = 1).
 */
function easeTurn(t: number): { value: number; speed: number } {
  const k = 1.35;
  const omt = 1 - t;
  const u = 1 - Math.pow(omt, k);
  const value = u * u * (3 - 2 * u);
  const du = omt > 0 ? k * Math.pow(omt, k - 1) : 0;
  const speed = 6 * u * (1 - u) * du;
  return { value, speed };
}

let frame = 0;
let observer: ResizeObserver | undefined;
let originalClip = '';
let originalTransform = '';
let originalFilter = '';
let originalVisibility = '';
let finished = false;
let cleaned = false;

function cleanup() {
  if (cleaned) return;
  cleaned = true;
  cancelAnimationFrame(frame);
  observer?.disconnect();
  document.removeEventListener('visibilitychange', onVisibilityChange);
  const page = props.page;
  page.style.clipPath = originalClip;
  page.style.transform = originalTransform;
  page.style.filter = originalFilter;
  page.style.visibility = originalVisibility;
}

function complete() {
  if (finished) return;
  finished = true;
  cancelAnimationFrame(frame);
  observer?.disconnect();
  document.removeEventListener('visibilitychange', onVisibilityChange);
  // Hold the exact final pose until ConfigView unmounts all sheets together
  // so an early-finishing sheet in a staggered multi-page flip never snaps back.
  emit('finish');
}

function onVisibilityChange() {
  if (document.hidden) complete();
}

onMounted(() => {
  const page = props.page;
  originalClip = page.style.clipPath;
  originalTransform = page.style.transform;
  originalFilter = page.style.filter;
  originalVisibility = page.style.visibility;

  if (!back.value || !creaseShadow.value || !edgeShadow.value || !motionBlur.value || !root.value) {
    return complete();
  }

  const width = page.clientWidth;
  const height = page.clientHeight;
  if (!width || !height) return complete();

  const computedPage = getComputedStyle(page);
  const cornerRadius = Math.min(height / 2, parseFloat(computedPage.borderTopLeftRadius) || 28);
  const baseFilter = computedPage.filter;
  const movingFilter = (baseFilter === 'none' ? '' : baseFilter + ' ') + 'url(#' + motionFilterId + ')';

  // Project the card onto the outward normal through the clicked edge. The
  // same clipping and cylinder geometry then works for top and side turns.
  const origin = props.origin;
  const normalX = origin ? (origin.x - 0.5) * width : width;
  const normalY = origin ? (origin.y - 0.5) * height : -height;
  const magnitude = Math.hypot(normalX, normalY) || 1;
  const cos = normalX / magnitude;
  const sin = normalY / magnitude;
  const corners: [number, number][] = [[0, 0], [width, 0], [width, height], [0, height]];
  const projected = corners.map(([x, y]) => ({ u: cos * x + sin * y, v: -sin * x + cos * y }));
  const minU = Math.min(...projected.map((point) => point.u));
  const length = Math.max(...projected.map((point) => point.u)) - minU;
  const curlRotate = `${((Math.atan2(sin, cos) * 180) / Math.PI).toFixed(3)}deg`;
  root.value!.style.setProperty('--curl-left', `${cos * minU}px`);
  root.value!.style.setProperty('--curl-top', `${sin * minU}px`);
  root.value!.style.setProperty('--curl-rotate', curlRotate);

  /** Cross-section of the upright card at paper coordinate `u` along the turn normal. */
  function crossSection(u: number) {
    const q = Math.min(length, Math.max(0, u)) + minU;
    const intersections: number[] = [];
    for (let i = 0; i < projected.length; i++) {
      const a = projected[i];
      const b = projected[(i + 1) % projected.length];
      if (Math.abs(a.u - b.u) < 1e-6) {
        if (Math.abs(q - a.u) < 1e-6) intersections.push(a.v, b.v);
        continue;
      }
      const t = (q - a.u) / (b.u - a.u);
      if (t >= 0 && t <= 1) intersections.push(a.v + t * (b.v - a.v));
    }
    const vMin = intersections.length ? Math.min(...intersections) : 0;
    const vMax = intersections.length ? Math.max(...intersections) : 0;
    return { vMin, len: vMax - vMin };
  }

  /** Clip the upright page to the half-plane u <= q (page-local pixels). */
  function flatClip(q: number): string {
    if (q >= length - 0.1) return '';
    const poly = corners;
    const edge = (pt: [number, number]) => cos * pt[0] + sin * pt[1] - minU - q;
    const out: [number, number][] = [];
    for (let i = 0; i < 4; i++) {
      const a = poly[i];
      const b = poly[(i + 1) % 4];
      const fa = edge(a);
      const fb = edge(b);
      if (fa <= 1e-6) out.push(a);
      if ((fa <= 1e-6) !== (fb <= 1e-6)) {
        const t = fa / (fa - fb);
        out.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
      }
    }
    return out.length ? `polygon(${out.map(([x, y]) => `${x.toFixed(2)}px ${y.toFixed(2)}px`).join(', ')})` : 'inset(0 100% 0 0)';
  }

  /** Place an upright box at local paper coordinates (u, v). */
  function diagonalFrame(u: number, v: number): string {
    const x = cos * (u + minU) - sin * v;
    const y = sin * (u + minU) + cos * v;
    return `translate3d(${x.toFixed(2)}px, ${y.toFixed(2)}px, 0) rotate(${curlRotate})`;
  }

  const dir = props.direction;
  const depthFront = Math.min(FAN_LAYERS, props.index);
  const depthRear = Math.min(FAN_LAYERS, props.count - props.index);

  // Forward starts from the current (possibly peeked) fan spacing and settles to resting spacing.
  // Backward starts from the current (possibly peeked) rear fan spacing and lands at resting front spacing.
  const frontX = dir > 0 ? props.startOffset.x : depthFront * FAN_STEP;
  const frontY = dir > 0 ? props.startOffset.y : -depthFront * FAN_STEP;
  const rearX = dir > 0 ? depthRear * FAN_STEP : props.startOffset.x;
  const rearY = dir > 0 ? -depthRear * FAN_STEP : props.startOffset.y;

  // Outer-most sheet (index = 0) wraps with the largest radius so stacked turning sheets never intersect.
  const outerLayer = Math.min(4, props.count - 1 - props.index);
  const maxRadius = Math.min(Math.min(width, height) * 0.065, 52) + outerLayer * 3;

  let lastBlurAttr = '';

  function draw(progress: number, progressSpeed = 0) {
    const p = clamp01(progress);
    const sinP = Math.sin(Math.PI * p);
    const lift = sinP > 0 ? Math.pow(sinP, 1.5) : 0;
    const radius = maxRadius * lift;

    const offX = frontX * (1 - p) + rearX * p;
    const offY = frontY * (1 - p) + rearY * p;
    const uOff = cos * offX + sin * offY;
    const vOff = -sin * offX + cos * offY;
    // Cylinder apex sits at bend + radius, clearing the stationary underlay's
    // leading corner along the diagonal.
    const bend = length + uOff - 0.45 * radius;

    // Exact inextensible arc-length conservation:
    // total sheet length = L_front + L_arc + L_back === length for all p in [0, 1].
    const arcLen = Math.PI * radius;
    const sLead = p * (length + arcLen);
    const sTail = sLead - length;

    // --- 1. Live front flat segment ---
    const flatWidth = Math.max(0, Math.min(length, -sTail));
    if (flatWidth > 0.25) {
      const uT = bend - flatWidth;
      const dx = cos * uT - sin * vOff;
      const dy = sin * uT + cos * vOff;
      page.style.visibility = originalVisibility;
      page.style.transform = `translate3d(${dx.toFixed(2)}px, ${dy.toFixed(2)}px, 0)`;
      page.style.clipPath = flatClip(flatWidth);
    } else {
      page.style.visibility = 'hidden';
      page.style.clipPath = 'inset(0 100% 0 0)';
    }

    // Subtle shutter blur follows the turn normal and real linear velocity (px/ms).
    const speedPxPerMs = length * Math.abs(progressSpeed);
    const blur = Math.min(1.0, speedPxPerMs * 0.24);
    if (blur > 0.14 && flatWidth > 0.25) {
      const attr = `${(blur * Math.abs(cos)).toFixed(2)} ${(blur * Math.abs(sin)).toFixed(2)}`;
      if (attr !== lastBlurAttr) {
        motionBlur.value!.setAttribute('stdDeviation', attr);
        lastBlurAttr = attr;
      }
      if (page.style.filter !== movingFilter) page.style.filter = movingFilter;
    } else if (page.style.filter !== originalFilter) {
      page.style.filter = originalFilter;
    }

    // --- 2. Half-cylinder strips (0 <= s <= pi * radius) ---
    const s0 = Math.max(0, sTail);
    const s1 = Math.min(arcLen, sLead);
    const shadeAlpha = clamp01(radius / 12);
    root.value!.style.setProperty('--curl-shade-alpha', shadeAlpha.toFixed(3));
    root.value!.style.setProperty('--curl-persp-x', `${bend.toFixed(1)}px`);
    root.value!.style.setProperty('--curl-persp-y', '0px');

    const overlap = Math.min(0.7, radius * 0.2);
    for (let i = 0; i < SEGMENTS; i++) {
      const strip = strips.value[i];
      if (!strip) continue;
      if (radius < 0.25) {
        strip.style.opacity = '0';
        continue;
      }
      const angle = angles[i];
      const a = Math.max(radius * angle.start, s0);
      const b = Math.min(radius * angle.end, s1);
      if (b - a < 0.08) {
        strip.style.opacity = '0';
        continue;
      }

      const thetaA = a / radius;
      const dTheta = (b - a) / radius;
      const thetaMid = thetaA + dTheta * 0.5;
      const chord = 2 * radius * Math.sin(dTheta * 0.5) + overlap;
      const x = bend + radius * Math.sin(thetaA);
      const z = -radius * (1 - Math.cos(thetaA));

      const sMid = (a + b) * 0.5;
      const section = crossSection(sMid - sTail);
      if (section.len < 0.2) {
        strip.style.opacity = '0';
        continue;
      }
      const scaleX = chord / BASE_STRIP_WIDTH;
      const deg = (thetaMid * 180) / Math.PI;

      strip.style.height = `${section.len.toFixed(2)}px`;
      strip.style.transform = `translate3d(${x.toFixed(2)}px, ${(section.vMin + vOff).toFixed(2)}px, ${z.toFixed(2)}px) rotateY(${deg.toFixed(2)}deg) scale3d(${scaleX.toFixed(4)}, 1, 1)`;
      strip.style.opacity = '1';
    }

    // --- 3. Flat rear segment (s >= pi * radius), flush to the cylinder exit ---
    const backWidth = Math.max(0, Math.min(length, sLead - arcLen));
    const backEl = back.value!;
    if (backWidth > 0.25) {
      const section = crossSection(length - backWidth * 0.5);
      backEl.style.width = `${backWidth.toFixed(2)}px`;
      backEl.style.height = `${section.len.toFixed(2)}px`;
      backEl.style.transform = `translate3d(${(bend - backWidth).toFixed(2)}px, ${(section.vMin + vOff).toFixed(2)}px, ${(-2 * radius).toFixed(2)}px)`;
      backEl.style.borderRadius = `${cornerRadius}px`;
      backEl.style.setProperty('--curl-back-shade', (lift * 0.9).toFixed(3));
      backEl.style.opacity = '1';
    } else {
      backEl.style.opacity = '0';
    }

    // --- 4. Shadows cast onto the stationary underlay card (clipped to its rounded bounds) ---
    const creaseEl = creaseShadow.value!;
    if (lift > 0.01 && radius > 0.4) {
      const shadowW = Math.max(24, radius * 1.65);
      const uStart = bend - shadowW * 0.78;
      const section = crossSection(uStart + shadowW * 0.5);
      creaseEl.style.width = `${shadowW.toFixed(1)}px`;
      creaseEl.style.height = `${section.len.toFixed(1)}px`;
      creaseEl.style.transform = diagonalFrame(uStart, section.vMin + vOff);
      creaseEl.style.opacity = (lift * 0.65).toFixed(3);
    } else {
      creaseEl.style.opacity = '0';
    }

    const edgeEl = edgeShadow.value!;
    if (flatWidth > 1 && lift > 0.01) {
      const uStart = bend - flatWidth - 24;
      const section = crossSection(bend - flatWidth);
      edgeEl.style.height = `${section.len.toFixed(1)}px`;
      edgeEl.style.transform = diagonalFrame(uStart, section.vMin + vOff);
      edgeEl.style.opacity = (lift * 0.65).toFixed(3);
    } else {
      edgeEl.style.opacity = '0';
    }
  }

  const initialP = dir > 0 ? 0 : 1;
  draw(initialP, 0);

  let virtualElapsed = 0;
  let lastTime: number | undefined;
  let playback = { position: 1, velocity: 0 };

  function tick(time: number) {
    if (finished) return;
    const dt = lastTime === undefined ? 0 : Math.min(48, Math.max(0, time - lastTime));
    lastTime = time;
    const previousRate = playback.position;
    playback = advanceSpring(playback, props.fastForward ? 1.85 : 1, dt / 1000, 50, 1);
    const rate = playback.position;
    virtualElapsed += dt * (previousRate + rate) * 0.5;

    const local = virtualElapsed - props.delay;
    if (local <= 0) {
      draw(initialP, 0);
      frame = requestAnimationFrame(tick);
      return;
    }

    const t = Math.min(1, local / props.duration);
    const { value, speed } = easeTurn(t);
    const p = dir > 0 ? value : 1 - value;
    const dpdt = (speed / props.duration) * rate;
    draw(p, dpdt);

    if (t < 1) {
      frame = requestAnimationFrame(tick);
    } else {
      draw(dir > 0 ? 1 : 0, 0);
      complete();
    }
  }

  frame = requestAnimationFrame(tick);
  observer = new ResizeObserver(() => {
    if (page.clientWidth !== width || page.clientHeight !== height) complete();
  });
  observer.observe(page);
  document.addEventListener('visibilitychange', onVisibilityChange);
});

onBeforeUnmount(() => {
  finished = true;
  cleanup();
});
</script>

<template>
  <div ref="root" class="page-curl" :data-turn-origin="origin?.side ?? 'rail'" aria-hidden="true" inert>
    <svg class="curl-filters" xmlns="http://www.w3.org/2000/svg" width="0" height="0">
      <defs>
        <filter :id="motionFilterId" x="-10%" y="-10%" width="120%" height="120%" color-interpolation-filters="sRGB">
          <feGaussianBlur ref="motionBlur" stdDeviation="0 0" />
        </filter>
      </defs>
    </svg>

    <!-- Rear flat segment: inner-most sheet (larger index) sits closest to the underlay card (500) -->
    <div class="curl-rear" :style="{ zIndex: 430 + index }">
      <div class="curl-frame">
        <div ref="back" class="curl-back"></div>
      </div>
    </div>

    <!-- Shadows cast onto the stationary underlay card (500), clipped to its rounded silhouette -->
    <div class="curl-cast-stage" :style="{ zIndex: 520 + (count - index) }">
      <div ref="creaseShadow" class="curl-crease-shadow"></div>
      <div ref="edgeShadow" class="curl-edge-shadow"></div>
    </div>

    <!-- 32 half-cylinder strips split at theta = pi/2 so the front wraps over 500 and the rear wraps behind 500 -->
    <div
      v-for="(angle, segment) in angles"
      :key="segment"
      class="curl-slice"
      :style="{ zIndex: segment < SEGMENTS / 2 ? 600 + (count - index) * 2 + 1 : 430 + index }">
      <div
        ref="strips"
        class="curl-strip"
        :style="{
          '--curl-light-start': angle.lightStart,
          '--curl-light-end': angle.lightEnd,
          '--curl-dark-start': angle.darkStart,
          '--curl-dark-end': angle.darkEnd,
        }"></div>
    </div>
  </div>
</template>

<style scoped>
.page-curl {
  /* Children must participate directly in `.card-stack`'s stacking context
     so front and rear halves bracket the stationary underlay card (z-index: 500). */
  display: contents;
  pointer-events: none;
}

.curl-filters {
  position: absolute;
  pointer-events: none;
}

.curl-rear {
  position: absolute;
  inset: 0;
  border-radius: var(--mdui-shape-corner-extra-large);
  overflow: hidden;
  pointer-events: none;
}

.curl-rear .curl-frame {
  position: absolute;
  top: var(--curl-top, 0px);
  left: var(--curl-left, 0px);
  width: 0;
  height: 0;
  transform-origin: 0 0;
  transform: rotate(var(--curl-rotate, -45deg));
}

.curl-slice {
  position: absolute;
  top: var(--curl-top, 0px);
  left: var(--curl-left, 0px);
  width: 0;
  height: 0;
  transform-origin: 0 0;
  transform: rotate(var(--curl-rotate, -45deg));
  pointer-events: none;
  perspective: 2000px;
  perspective-origin: var(--curl-persp-x, 0px) var(--curl-persp-y, 0px);
}

.curl-cast-stage {
  position: absolute;
  inset: 0;
  border-radius: var(--mdui-shape-corner-extra-large);
  overflow: hidden;
  pointer-events: none;
}

.curl-back,
.curl-strip {
  position: absolute;
  top: 0;
  left: 0;
  height: 0;
  transform-origin: left center;
  background-color: rgb(var(--mdui-color-surface));
  will-change: transform, opacity;
}

.curl-back {
  border: 1px solid rgba(var(--mdui-color-on-surface), 0.38);
  box-shadow: var(--mdui-elevation-level1);
  overflow: hidden;
  opacity: 0;
}

.curl-back::after {
  content: '';
  position: absolute;
  inset: 0;
  background: linear-gradient(90deg, rgba(0, 0, 0, 0.02) 0%, rgba(0, 0, 0, 0.05) 65%, rgba(0, 0, 0, 0.14) 100%);
  opacity: var(--curl-back-shade, 0);
  pointer-events: none;
}

.curl-strip {
  width: 16px;
  border-block: 1px solid rgba(var(--mdui-color-on-surface), 0.38);
  opacity: 0;
}

.curl-strip::after {
  content: '';
  position: absolute;
  inset: 0;
  background-image:
    linear-gradient(90deg, rgba(255, 255, 255, var(--curl-light-start)), rgba(255, 255, 255, var(--curl-light-end))),
    linear-gradient(90deg, rgba(0, 0, 0, var(--curl-dark-start)), rgba(0, 0, 0, var(--curl-dark-end)));
  opacity: var(--curl-shade-alpha, 1);
  pointer-events: none;
}

.curl-crease-shadow {
  position: absolute;
  top: 0;
  left: 0;
  height: 0;
  transform-origin: 0 0;
  background: linear-gradient(
    90deg,
    transparent 0%,
    rgba(0, 0, 0, 0.08) 38%,
    rgba(0, 0, 0, 0.28) 76%,
    rgba(0, 0, 0, 0.14) 90%,
    transparent 100%
  );
  opacity: 0;
  will-change: transform, opacity;
}

.curl-edge-shadow {
  position: absolute;
  top: 0;
  left: 0;
  width: 26px;
  height: 0;
  transform-origin: 0 0;
  background: linear-gradient(90deg, transparent 0%, rgba(0, 0, 0, 0.24) 100%);
  opacity: 0;
  will-change: transform, opacity;
}
</style>
