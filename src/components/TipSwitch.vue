<script setup lang="ts">
import TooltipIcon from './TooltipIcon.vue';
import MdSwitch from './md/MdSwitch.vue';

/**
 * A labelled switch with an optional tooltip.
 *
 * `modelValue` is declared explicitly: it used to reach the inner Vuetify `<v-switch>`
 * only through Vue's attribute fallthrough, which no longer works now that the root is a
 * wrapper component — every `v-model` on a TipSwitch would have silently stopped updating.
 */
defineProps<{
  modelValue?: boolean;
  label: string;
  tooltip?: string;
  desc?: string;
  hideLabel?: boolean;
  disabled?: boolean;
}>();

defineEmits<{
  'update:modelValue': [value: boolean];
}>();
</script>

<template>
  <div class="tip-switch" :class="{ 'is-disabled': disabled }">
    <MdSwitch
      :model-value="modelValue"
      :label="label"
      :disabled="disabled"
      @update:model-value="$emit('update:modelValue', $event)" />
    <div class="tip-switch-text">
      <span v-if="!hideLabel" class="tip-switch-label">
        {{ label }}
        <TooltipIcon v-if="tooltip" :tooltip="tooltip" />
      </span>
      <TooltipIcon v-else-if="tooltip" :tooltip="tooltip" />
      <span v-if="desc" class="tip-switch-desc">{{ desc }}</span>
    </div>
  </div>
</template>

<style scoped>
/* The switch and the text are two items of one centred row, and the label and its
   supporting text are one tight block. Laying the description out as a grid row
   instead put it two boxes down — below the 40px switch rather than below the 20px
   label — which left a ten-pixel gap above it. The block keeps the same 1px the
   input rows use between a field and its hint. */
.tip-switch {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
}

.tip-switch.is-disabled {
  opacity: 0.5;
}

.tip-switch-text {
  display: flex;
  flex-direction: column;
  gap: 1px;
  flex: 1 1 auto;
  min-width: 0;
}

.tip-switch-label {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  color: rgb(var(--mdui-color-on-surface));
  font-size: 15px;
  line-height: 1.35;
}

.tip-switch-desc {
  font-size: 11px;
  line-height: 1.5;
  color: rgb(var(--mdui-color-on-surface-variant));
  opacity: 0.72;
}
</style>
