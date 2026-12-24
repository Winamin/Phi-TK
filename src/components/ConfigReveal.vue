<script setup lang="ts">
import { onBeforeUnmount, ref, watch } from 'vue';

const props = defineProps<{ show: boolean; reducedMotion: boolean }>();
const rendered = ref(props.show);
const running = new Map<HTMLElement, Animation>();

watch(
  () => props.show,
  (show) => {
    // v-show hides a cancelled leave before its cancellation hook runs.
    // Capture the visible pose while the previous display value still applies.
    for (const element of running.keys()) freeze(element);
    if (show) rendered.value = true;
  },
  { flush: 'sync' },
);

function clear(element: HTMLElement) {
  element.style.removeProperty('height');
  element.style.removeProperty('opacity');
  element.style.removeProperty('overflow');
}

function freeze(node: Element) {
  const element = node as HTMLElement;
  const animation = running.get(element);
  if (!animation) return;
  const height = element.getBoundingClientRect().height;
  const opacity = getComputedStyle(element).opacity;
  animation.onfinish = null;
  animation.cancel();
  running.delete(element);
  element.style.height = `${height}px`;
  element.style.opacity = opacity;
}

// Vue's JS transition hooks own completion. WAAPI cancellation leaves the
// current height available to a reversed transition, then releases inline styles.
function animate(node: Element, done: () => void, entering: boolean) {
  const element = node as HTMLElement;
  const startHeight = entering && !element.style.height ? 0 : element.getBoundingClientRect().height;
  const startOpacity = element.style.opacity || (entering ? '0' : '1');
  element.inert = !entering;
  if (props.reducedMotion) {
    clear(element);
    done();
    return;
  }
  element.style.overflow = 'hidden';
  const animation = element.animate(
    [
      { height: `${startHeight}px`, opacity: startOpacity },
      { height: entering ? `${element.scrollHeight}px` : '0px', opacity: entering ? 1 : 0 },
    ],
    { duration: 180, easing: 'cubic-bezier(0.2, 0, 0, 1)', fill: 'both' },
  );
  running.set(element, animation);
  animation.onfinish = () => {
    running.delete(element);
    clear(element);
    animation.cancel();
    done();
  };
}

function afterLeave() {
  if (!props.show) rendered.value = false;
}

watch(
  () => props.reducedMotion,
  (reduce) => {
    if (reduce) for (const animation of running.values()) animation.finish();
  },
);
onBeforeUnmount(() => {
  for (const animation of running.values()) {
    animation.onfinish = null;
    animation.cancel();
  }
  running.clear();
});
</script>

<template>
  <Transition
    :css="false"
    @enter="(element, done) => animate(element, done, true)"
    @leave="(element, done) => animate(element, done, false)"
    @enter-cancelled="freeze"
    @leave-cancelled="freeze"
    @after-leave="afterLeave">
    <div v-show="show" class="config-reveal" :inert="!show" :aria-hidden="!show || undefined">
      <slot v-if="rendered" />
    </div>
  </Transition>
</template>

<style scoped>
.config-reveal {
  display: flow-root;
}
</style>
