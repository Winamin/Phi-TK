<script setup lang="ts">
import { computed, nextTick, onMounted, ref, useAttrs, watch } from 'vue';
import { labelShadowControl } from '../../a11y';

/**
 * `v-model`-capable wrapper around `<mdui-select>`.
 *
 * Two mdui quirks are handled here so no call site has to:
 *  - `<mdui-select>` fires **only** `change` — it has no `input` event.
 *  - its `value` is always a string, so numeric models would come back as strings.
 *    The original, correctly-typed item value is emitted instead.
 *
 * `items` accepts the same shapes the previous `<v-select>` call sites used: a plain
 * array of strings/numbers, or an array of objects addressed by `itemTitle`/`itemValue`.
 */
type Primitive = string | number;
type Item = Primitive | Record<string, unknown>;

const props = withDefaults(
  defineProps<{
    modelValue?: unknown;
    items: readonly Item[];
    itemTitle?: string;
    itemValue?: string;
  }>(),
  { itemTitle: 'title', itemValue: 'value' },
);

const emit = defineEmits<{
  'update:modelValue': [value: unknown];
}>();

const el = ref<HTMLElement & { value?: string }>();
const attrs = useAttrs();

function syncLabel() {
  const source = [attrs.label, attrs.placeholder].find(
    (v): v is string => typeof v === 'string' && v.length > 0,
  );
  labelShadowControl(el.value, 'mdui-text-field input', source ?? '');
}

onMounted(syncLabel);

watch(
  () => [attrs.label, attrs.placeholder],
  async () => {
    await nextTick();
    syncLabel();
  },
);

/** Flattens both accepted `items` shapes into `{ key, label, value }`. */
const options = computed(() =>
  props.items.map((item) => {
    const value = typeof item === 'object' && item !== null ? (item as Record<string, unknown>)[props.itemValue] : item;
    const label = typeof item === 'object' && item !== null ? String((item as Record<string, unknown>)[props.itemTitle]) : String(item);
    return { key: String(value), label, value };
  }),
);

const selectedKey = computed(() => (props.modelValue === null || props.modelValue === undefined ? '' : String(props.modelValue)));

// `<mdui-menu>` emits `change` whenever its selection changes — including when
// `value` is written programmatically (a model or item-list update). Those echoes are
// indistinguishable from real picks by payload alone, and can even carry a stale echo
// mid-transition, so only accept a change shortly after the user actually interacts
// with the control.
let userActive = false;
let userActiveTimer: number | undefined;
function markUserActive() {
  userActive = true;
  window.clearTimeout(userActiveTimer);
  userActiveTimer = window.setTimeout(() => {
    userActive = false;
  }, 400);
}

function onChange(e: Event) {
  if (!userActive) return;
  userActive = false;
  window.clearTimeout(userActiveTimer);
  const key = (e.target as HTMLElement & { value: string }).value;
  if (key === selectedKey.value) return;
  const match = options.value.find((o) => o.key === key);
  if (!match) {
    // Unknown key: only a clearable select can legitimately report '' here.
    const clearable = attrs.clearable !== undefined && attrs.clearable !== false;
    if (clearable && key === '') emit('update:modelValue', '');
    return;
  }
  emit('update:modelValue', match.value);
}

// `<mdui-select>` resolves its display label from its `<mdui-menu-item>` children, so a
// value set while the option list is still changing can be dropped. Re-assert it once the
// new children are in the DOM.
watch(
  () => props.items,
  async () => {
    await nextTick();
    if (el.value) el.value.value = selectedKey.value;
  },
);
</script>

<template>
  <mdui-select
    ref="el"
    :value="selectedKey"
    @pointerdown="markUserActive"
    @keydown="markUserActive"
    @click="markUserActive"
    @change="onChange">
    <mdui-icon-arrow-drop-down slot="end-icon" aria-hidden="true"></mdui-icon-arrow-drop-down>
    <mdui-menu-item v-for="opt in options" :key="opt.key" :value="opt.key">{{ opt.label }}</mdui-menu-item>
  </mdui-select>
</template>
