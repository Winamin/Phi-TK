<i18n>
en:
  render: Render
  rpe: RPE
  tasks: Tasks
  about: About
  batch-render: Batch Render
  setting: Setting
  more: More
  skip-to-content: Skip to content
  main-nav: Main navigation
  main-content: Main content
  batch-render-short: Batch

zh-CN:
  render: 渲染
  rpe: RPE
  tasks: 任务列表
  about: 关于
  batch-render: 批量渲染
  setting: 设置
  more: 更多
  skip-to-content: 跳到主要内容
  main-nav: 主导航
  main-content: 主要内容
  batch-render-short: 批量

</i18n>

<script lang="ts">
import { ref, watch } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { useI18n } from 'vue-i18n';

const onLoaded = ref<() => void>();
const component = ref();

watch(component, (comp) => {
  if (comp && onLoaded.value) onLoaded.value();
});

export function useOnLoaded() {
  return onLoaded;
}

declare global {
  interface Window {
    goto: (name: string) => void;
  }
}
</script>

<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, reactive } from 'vue';
import { convertFileSrc } from '@tauri-apps/api/core';
import { useWindowSize } from './window-size';
import { announce } from './a11y';
import { setTitle } from './common';
const { t, locale } = useI18n();
const route = useRoute();
const router = useRouter();

/**
 * MD3's adaptive navigation: a side rail for the `medium` class and up,
 * `<mdui-navigation-bar>` below it. The rail is a side column and the bar is
 * a bottom row, so the main content area changes shape with it — that is the
 * whole point of the size classes, and a fixed rail on a phone-width window
 * would eat most of the horizontal space.
 */
const { isCompact } = useWindowSize();

/** Icons are `@mdui/icons` custom-element tag names, rendered through `<component :is>`. */
const navItems = [
  { key: 'render', icon: 'mdui-icon-play-circle--outlined', activeIcon: 'mdui-icon-play-circle' },
  { key: 'rpe', icon: 'mdui-icon-menu-book--outlined', activeIcon: 'mdui-icon-menu-book' },
  { key: 'tasks', icon: 'mdui-icon-dns--outlined', activeIcon: 'mdui-icon-dns' },
  { key: 'batch-render', icon: 'mdui-icon-pending-actions--outlined', activeIcon: 'mdui-icon-pending-actions' },
  { key: 'setting', icon: 'mdui-icon-settings--outlined', activeIcon: 'mdui-icon-settings' },
  { key: 'about', icon: 'mdui-icon-info--outlined', activeIcon: 'mdui-icon-info' },
];

/**
 * The bottom bar shows the label of the selected destination only, and on a
 * phone each destination is ~68px wide. "Batch Render" wraps onto a second line
 * that the bar's fixed 5rem height clips, so the longest destination takes a
 * shorter label there. The rail keeps the full label.
 */
const shortNavLabels: Record<string, string> = { 'batch-render': 'batch-render-short' };
function navLabel(key: string) {
  const short = shortNavLabels[key];
  return t(short ?? key);
}

const navigateTo = (name: string) => {
  router.push({ name });
};

window.goto = navigateTo;

/**
 * `<mdui-navigation-bar>` also fires `change` when its `value` is set programmatically —
 * which happens on every route change, since `value` mirrors `route.name`. Ignoring
 * no-op transitions keeps that from bouncing back into the router.
 */
function onNavChange(e: Event) {
  const name = (e.target as HTMLElement & { value?: string }).value;
  if (name && name !== route.name) navigateTo(name);
}

function onNavKey(e: KeyboardEvent, name: string) {
  if (e.key !== 'Enter' && e.key !== ' ') return;
  e.preventDefault();
  e.stopPropagation();
  navigateTo(name);
}

/* ── Sliding selection pill ────────────────────────────────────────────────
   One indicator element is shared by every destination, and it is moved with a
   transform rather than each item painting its own background. That is what
   makes the selection read as a single object travelling between destinations —
   and it is the only way to get an overshoot: a background on the item itself
   cannot leave the row it belongs to. */

const railEl = ref<HTMLElement>();
const itemEls = new Map<string, HTMLElement>();
const indicator = reactive({ x: 0, y: 0, width: 0, height: 0 });
/** Gates the movement transition, so the first measurement snaps into place. */
const indicatorReady = ref(false);

let resizeObserver: ResizeObserver | undefined;

function setItemRef(key: string) {
  return (el: unknown) => {
    if (el instanceof HTMLElement) {
      itemEls.set(key, el);
      resizeObserver?.observe(el);
    } else {
      itemEls.delete(key);
    }
  };
}

/**
 * Reads the active destination's box out of the layout. `offset*` rather than
 * `getBoundingClientRect()`: the rail scrolls, and offsets are already relative
 * to the rail's padding box, so the pill stays glued to its row while scrolling
 * and no scroll listener is needed. A zero width means the rail is `display:
 * none` (or not laid out yet) — keep the last known box instead of collapsing.
 */
function updateIndicator() {
  const el = itemEls.get(route.name as string);
  if (!el || el.offsetWidth === 0) return;
  indicator.x = el.offsetLeft;
  indicator.y = el.offsetTop;
  indicator.width = el.offsetWidth;
  indicator.height = el.offsetHeight;
}

const indicatorStyle = computed(() => ({
  transform: `translate(${indicator.x}px, ${indicator.y}px)`,
  width: `${indicator.width}px`,
  height: `${indicator.height}px`,
}));

/**
 * Measures now, then again on the next two frames.
 *
 * A single measurement is not enough: the list is centred with auto margins, so
 * its position depends on the *sum* of the destinations' heights, and both the
 * rail's height and the label metrics finish settling a frame or two after
 * mount (fonts, layout). Those late changes are positional, not dimensional, so
 * a ResizeObserver never fires for them — the pill simply stays where it was
 * first measured. Re-reading a couple of frames later is cheap and closes it.
 */
function settleIndicator() {
  updateIndicator();
  requestAnimationFrame(() => {
    updateIndicator();
    requestAnimationFrame(updateIndicator);
  });
}

const retryTimers: number[] = [];

watch(
  () => route.name,
  () => void nextTick(settleIndicator),
);

const mainEl = ref<HTMLElement>();
let firstRoute = true;

watch(
  () => route.fullPath,
  async () => {
    await nextTick();
    const active = document.activeElement as HTMLElement | null;
    const inside = active && mainEl.value?.contains(active);
    if (!inside) mainEl.value?.focus({ preventScroll: true });

    if (firstRoute) {
      firstRoute = false;
      return;
    }
    const title = t('title-' + ((route.name as string | undefined) ?? 'default'));
    if (title) announce(title);
  },
);

watch(locale, () => {
  setTitle(t('title-' + ((route.name as string | undefined) ?? 'default')));
});

const customBackground = ref<string | null>(null);

/**
 * Views that take over the whole window hide the app rail while they are mid-flow.
 *
 * The rail is app chrome, so it lives here rather than in the view — which means
 * a view that wants it out of the way has to say so. RenderView raises
 * this while a step is open and drops it again when the flow finishes, so the rail
 * comes back once the user is done rather than staying hidden.
 */
const railHidden = ref(false);

function onRailHidden(e: Event) {
  railHidden.value = (e as CustomEvent<boolean>).detail === true;
}

/* The rail is `v-if`/`v-show`-gated, so it is re-created and re-shown without any
   route change; both need a fresh measurement (and a re-observed rail) afterwards. */
watch([isCompact, railHidden], async () => {
  await nextTick();
  if (railEl.value) resizeObserver?.observe(railEl.value);
  settleIndicator();
});

onMounted(() => {
  window.addEventListener('rail-hidden', onRailHidden as EventListener);
});
onUnmounted(() => {
  window.removeEventListener('rail-hidden', onRailHidden as EventListener);
});

onMounted(() => {
  /* Labels change width with the locale and with the webfont swap, and the rail
     itself changes width with the window — all of which move the target box. */
  resizeObserver = new ResizeObserver(() => updateIndicator());
  if (railEl.value) resizeObserver.observe(railEl.value);
  for (const el of itemEls.values()) resizeObserver.observe(el);

  settleIndicator();
  void document.fonts?.ready.then(updateIndicator);
  requestAnimationFrame(() => {
    indicatorReady.value = true;
  });

  /* The rail's height can also change without either of its observed boxes
     changing size first — the window finishing its own startup resize is the
     common case, and it shoves the centred list around. A plain `resize` handler
     is cheap and catches it; the delayed re-reads cover the frame ordering. */
  window.addEventListener('resize', settleIndicator);
  retryTimers.push(window.setTimeout(settleIndicator, 100), window.setTimeout(settleIndicator, 400));
});
onUnmounted(() => {
  window.removeEventListener('resize', settleIndicator);
  for (const id of retryTimers) window.clearTimeout(id);
  retryTimers.length = 0;
  resizeObserver?.disconnect();
  resizeObserver = undefined;
});

onMounted(() => {
  customBackground.value = localStorage.getItem('customBackground');
  window.addEventListener('customBackgroundChanged', ((event: CustomEvent) => {
    customBackground.value = event.detail;
  }) as EventListener);
});

const backgroundStyle = computed(() => {
  if (customBackground.value) {
    try {
      const imageUrl = convertFileSrc(customBackground.value);
      return {
        backgroundImage: `url('${imageUrl}')`,
        backgroundSize: 'cover',
        backgroundPosition: 'center',
        backgroundRepeat: 'no-repeat',
        backgroundAttachment: 'fixed',
      };
    } catch {
      return {};
    }
  }
  return {};
});
</script>

<template>
  <a class="skip-link" href="#main-content" @click.prevent="mainEl?.focus()">{{ t('skip-to-content') }}</a>

  <!-- The wallpaper sits outside <mdui-layout>: it is the only place the user's image is
       meant to show through, and every surface above it is an opaque MD3 container. -->
  <div v-if="customBackground" class="custom-bg-layer" :style="backgroundStyle"></div>
  <div v-if="customBackground" class="custom-bg-overlay"></div>

  <mdui-layout full-height>
    <!-- Medium and up: a side rail. -->
    <nav v-if="!isCompact" v-show="!railHidden" ref="railEl" class="nav-rail" role="navigation" :aria-label="t('main-nav')">
      <span class="nav-indicator" :class="{ 'is-ready': indicatorReady }" :style="indicatorStyle" aria-hidden="true"></span>

      <div class="nav-list">
        <button
          v-for="item in navItems"
          :key="item.key"
          :ref="setItemRef(item.key)"
          type="button"
          class="nav-item"
          :class="{ 'is-active': route.name === item.key }"
          :aria-current="route.name === item.key ? 'page' : undefined"
          @click="navigateTo(item.key)">
          <span class="nav-item-icon">
            <component :is="item.icon" class="icon-inactive" />
            <component :is="item.activeIcon" class="icon-active" />
          </span>
          <span class="nav-item-label">{{ t(item.key) }}</span>
        </button>
      </div>
    </nav>

    <mdui-layout-main id="main-content" ref="mainEl" class="md-route-target" role="main" tabindex="-1" :aria-label="t('main-content')">
      <router-view v-slot="{ Component }">
        <Suspense timeout="0">
          <template #default>
            <component :is="Component" ref="component" class="route-view" />
          </template>
          <template #fallback>
            <div class="loading-container">
              <mdui-circular-progress></mdui-circular-progress>
            </div>
          </template>
        </Suspense>
      </router-view>
    </mdui-layout-main>

    <!-- Compact: a bottom bar. Declared after the main area so the layout system
         reserves space at the bottom edge rather than around the content. -->
    <mdui-navigation-bar
      v-if="isCompact"
      v-show="!railHidden"
      label-visibility="selected"
      role="navigation"
      :aria-label="t('main-nav')"
      :value="route.name as string"
      @change="onNavChange">
      <mdui-navigation-bar-item
        v-for="item in navItems"
        :key="item.key"
        :value="item.key"
        role="link"
        tabindex="0"
        :aria-current="route.name === item.key ? 'page' : undefined"
        :aria-label="t(item.key)"
        @keydown="onNavKey($event, item.key)">
        {{ navLabel(item.key) }}
        <span slot="icon" class="rail-icon"><component :is="item.icon" /></span>
        <span slot="active-icon" class="rail-icon"><component :is="item.activeIcon" /></span>
      </mdui-navigation-bar-item>
    </mdui-navigation-bar>
  </mdui-layout>
</template>

<style scoped>
.skip-link {
  position: fixed;
  top: 8px;
  inset-inline-start: 8px;
  z-index: 4000;
  padding: 10px 16px;
  border-radius: var(--mdui-shape-corner-full);
  background-color: rgb(var(--mdui-color-primary));
  color: rgb(var(--mdui-color-on-primary));
  font-size: var(--mdui-typescale-label-large-size);
  font-weight: var(--mdui-typescale-label-large-weight);
  text-decoration: none;
  transform: translateY(-200%);
  transition: transform var(--app-motion-duration-effects-fast) var(--mdui-motion-easing-standard);
}

.skip-link:focus-visible {
  transform: translateY(0);
  outline: 2px solid rgb(var(--mdui-color-on-primary));
  outline-offset: -4px;
}

mdui-navigation-bar-item:focus-visible {
  outline: 2px solid rgb(var(--mdui-color-primary));
  outline-offset: -2px;
  border-radius: var(--mdui-shape-corner-full);
}

.custom-bg-layer {
  position: fixed;
  inset: 0;
  pointer-events: none;
  z-index: 0;
}

/* Vignette that keeps foreground text legible over an arbitrary wallpaper. Built from the
   background token so it darkens in dark mode and lightens in light mode. */
.custom-bg-overlay {
  position: fixed;
  inset: 0;
  background: radial-gradient(
    ellipse at center,
    rgba(var(--mdui-color-background), 0) 0%,
    rgba(var(--mdui-color-background), 0.45) 40%,
    rgba(var(--mdui-color-background), 0.92) 100%
  );
  pointer-events: none;
  z-index: 0;
}

/* `<mdui-layout>` and `<mdui-layout-main>` are transparent by default, so the wallpaper
   shows through behind the view's own surfaces. The rail deliberately stays opaque
   `surface` — MD3 treats it as chrome, not as part of the backdrop.

   `v-show` (not `v-if`) hides the rail: it is a flex sibling of `mdui-layout-main`,
   so `display: none` is enough for the main area to reclaim the full width, and
   keeping the element alive preserves the ripple/scroll state on the way back. */

.rail-icon {
  display: flex;
}

/* ===== Side rail: icon + label rows, one shared sliding pill =====

   The rail is a plain `<nav>` rather than `<mdui-navigation-rail>`: the row
   layout (icon and label side by side inside a full-height pill) and, above all,
   a selection pill that travels *between* rows and overshoots are both outside
   what the MD3 rail's shadow parts allow. `mdui-layout` is a flex row, so the
   nav takes the rail's place as a flex sibling with no other change. */

.nav-rail {
  /* The pill's travel uses its own spring instead of the shared `spatial` ones:
     those are ζ = 0.9, which overshoots by well under 1% and would read as a
     plain ease-out. ζ = 0.65 / k = 600 is the smallest overshoot that still
     reads as a bounce — 6.8%, so on a ~64px hop the pill runs ~4px past the
     target and settles back. */
  --nav-indicator-duration: 423ms;
  --nav-indicator-spring: cubic-bezier(0.34, 1.26, 0.64, 1);

  position: relative;
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  flex-shrink: 0;
  /* Hugs the widest destination instead of a fixed 216px rail: the pills would
     otherwise end ~100px short of the content, which reads as a gap rather than
     as chrome. */
  width: fit-content;
  padding: 12px;
  overflow-x: hidden;
  overflow-y: auto;
  background-color: rgb(var(--mdui-color-surface));
}

/* The destinations sit centred in the rail's height, matching MD3's
   `alignment="center"`. `margin-block: auto` rather than `justify-content:
   center`: auto margins resolve to 0 once the list is taller than the rail, so
   an overflowing rail still starts at the first destination and scrolls, where
   `center` would push the top items out of reach.

   A grid (not flex column) so every pill shares one column width: labels differ
   in length per locale, and ragged pill edges would leave a different gap
   between each row and the content. It also keeps the indicator's width
   constant, so only its position animates. */
.nav-list {
  display: grid;
  gap: 4px;
  margin-block: auto;
}

@supports (transition-timing-function: linear(0, 1)) {
  /* prettier-ignore */
  .nav-rail {
    --nav-indicator-spring: linear(0, 0.0157, 0.0579, 0.1196, 0.1948, 0.2783, 0.3658, 0.4538, 0.5396, 0.6209, 0.6964, 0.765, 0.826, 0.8793, 0.9248, 0.9629, 0.994, 1.0186, 1.0374, 1.051, 1.0602, 1.0656, 1.0679, 1.0676, 1.0654, 1.0616, 1.0568, 1.0513, 1.0454, 1.0394, 1.0335, 1.0278, 1.0225, 1.0177, 1.0133, 1.0095, 1.0062, 1.0034, 1.0011, 0.9993, 0.9979, 0.9968, 0.9961, 0.9956, 0.9954, 0.9954, 0.9955, 0.9957, 0.996, 0.9964, 0.9968, 0.9972, 0.9976, 0.998, 0.9983, 0.9987, 1);
  }
}

/* Positioned against the rail's padding box and moved with a transform, so the
   pill is never re-laid-out while it travels — only composited. `opacity` is the
   only thing animated before `is-ready`, which keeps the very first measurement
   (from 0,0) from being animated in from the top-left corner. */
.nav-indicator {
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

.nav-indicator.is-ready {
  opacity: 1;
  transition:
    transform var(--nav-indicator-duration) var(--nav-indicator-spring),
    width var(--app-motion-duration-effects-default) var(--app-motion-spring-effects-default),
    height var(--app-motion-duration-effects-default) var(--app-motion-spring-effects-default),
    opacity var(--app-motion-duration-effects-fast) linear;
}

.nav-item {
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
  transition: color var(--app-motion-duration-effects-fast) var(--app-motion-spring-effects-fast);
}

/* MD3 state layer. A pseudo-element rather than a `background-color` on the
   button, so hover/press tint the pill underneath instead of painting over it. */
.nav-item::before {
  content: '';
  position: absolute;
  inset: 0;
  border-radius: inherit;
  background-color: rgb(var(--mdui-color-on-surface));
  opacity: 0;
  pointer-events: none;
  transition: opacity var(--app-motion-duration-effects-fast) var(--app-motion-spring-effects-fast);
}

.nav-item:hover::before {
  opacity: 0.06;
}

.nav-item:active::before {
  opacity: 0.12;
}

.nav-item.is-active {
  color: rgb(var(--mdui-color-on-secondary-container));
}

.nav-item.is-active::before {
  background-color: rgb(var(--mdui-color-on-secondary-container));
}

.nav-item:focus-visible {
  outline: 2px solid rgb(var(--mdui-color-primary));
  outline-offset: -2px;
}

/* Both icon states are stacked in one grid cell and cross-faded, so the
   outlined→filled swap is a colour change rather than a pop. */
.nav-item-icon {
  display: grid;
  place-items: center;
  flex-shrink: 0;
  width: 24px;
  height: 24px;
  font-size: 24px;
}

.nav-item-icon > * {
  grid-area: 1 / 1;
  transition: opacity var(--app-motion-duration-effects-fast) var(--app-motion-spring-effects-fast);
}

.nav-item-icon .icon-active {
  opacity: 0;
}

.nav-item.is-active .nav-item-icon .icon-inactive {
  opacity: 0;
}

.nav-item.is-active .nav-item-icon .icon-active {
  opacity: 1;
}

.md-route-target {
  /* mdui's host style is `flex: 1 0 auto` — shrink 0. A view whose content
     needs more than "window minus rail" therefore stays at `max-width: 100%`
     of the whole window and the layout clips its trailing edge, which reads as
     cards that refuse to compress. Let the main area narrow so views reflow. */
  flex-shrink: 1;
  min-width: 0;
  overflow-x: clip;
  scrollbar-gutter: stable;
}

/* MD3 shared-axis X entrance for top-level destinations.
   The rail sits on the leading edge, so destinations are siblings along the
   horizontal axis and sliding them in from the trailing side states that
   relationship. A vertical rise would imply a stack that does not exist here.

   `backwards`, never `both`: a filled transform animation leaves this element with a
   computed transform of `matrix(1, 0, 0, 1, 0, 0)` rather than `none`, which makes the
   whole view a containing block for `position: fixed` descendants. Every mdui dropdown,
   select and tooltip panel in the view is such an element, so the forward fill would
   offset all of them by the view's own origin. */
.route-view {
  width: 100%;
  /* A definite height for the view roots (`height: 100%`), so they stop at the
     area `mdui-layout-main` leaves between the system status bar and the bottom
     destination bar instead of reaching past both. */
  height: 100%;
  min-height: 100%;
  animation: route-enter var(--app-motion-duration-spatial-default) var(--app-motion-spring-spatial-default, var(--mdui-motion-easing-emphasized-decelerate)) backwards;
}

/* Android runs edge-to-edge: the webview is drawn under the system status bar and
   the gesture/navigation inset. Pad the layout by the safe areas so the first row
   of every page starts below the status bar and the rail clears landscape cutouts.
   The bottom inset is handled together with the navigation bar below, which is
   where the bar's own content has to stay clear of the gesture area. */
mdui-layout {
  padding-top: env(safe-area-inset-top);
  padding-left: env(safe-area-inset-left);
  padding-right: env(safe-area-inset-right);
}

/* Grow the bottom bar by the gesture inset and keep its destinations in the
   original 5rem band above it. `mdui-layout-main` is padded by this measured
   height automatically, so views no longer reserve the bar themselves. */
mdui-navigation-bar {
  height: calc(5rem + env(safe-area-inset-bottom));
  padding-bottom: env(safe-area-inset-bottom);
}

@keyframes route-enter {
  from {
    opacity: 0;
    transform: translateX(24px);
  }
  to {
    opacity: 1;
    transform: none;
  }
}

.loading-container {
  display: flex;
  justify-content: center;
  align-items: center;
  min-height: 100%;
}
</style>
