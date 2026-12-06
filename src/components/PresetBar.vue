<i18n>
en:
  presets: Presets
  preset-new: New
  preset-save: Save
  preset-delete: Delete

zh-CN:
  presets: 预设
  preset-new: 新建
  preset-save: 保存
  preset-delete: 删除

</i18n>

<script setup lang="ts">
import { useI18n } from 'vue-i18n';
import MdSelect from './md/MdSelect.vue';

/**
 * The preset row at the head of a settings card: which stored configuration is
 * loaded, and the three actions that manage them.
 *
 * It is a component rather than six copies of the markup because the settings
 * pane shows one card per destination (see `ConfigView`'s card stack), so this
 * row exists once on screen but six times in the template. A component keeps the
 * select and the three buttons — and their disabled states — defined once.
 *
 * The row is presentational: the preset itself, and what "save" even means, stay
 * in `ConfigView`. This only reports what was touched.
 */
const { t } = useI18n();

defineProps<{
  /** `key` of the loaded preset. */
  modelValue: string;
  /** Stored presets; `<mdui-select>` reads `name` for the title and `key` for the value. */
  items: ReadonlyArray<{ key: string; name: string }>;
  /** False for the built-in preset, which can be neither saved over nor deleted. */
  savable: boolean;
}>();

const emit = defineEmits<{
  'update:modelValue': [value: string];
  create: [];
  save: [];
  remove: [];
}>();
</script>

<template>
  <div class="preset-bar">
    <MdSelect
      class="preset-select"
      variant="outlined"
      :model-value="modelValue"
      :items="items"
      item-title="name"
      item-value="key"
      :label="t('presets')"
      @update:model-value="(value: unknown) => emit('update:modelValue', String(value))" />

    <mdui-button variant="text" @click="emit('create')">
      <mdui-icon-add slot="icon"></mdui-icon-add>
      {{ t('preset-new') }}
    </mdui-button>
    <mdui-button variant="text" :disabled="!savable" @click="emit('save')">
      <mdui-icon-save--outlined slot="icon"></mdui-icon-save--outlined>
      {{ t('preset-save') }}
    </mdui-button>
    <mdui-button variant="text" :disabled="!savable" @click="emit('remove')">
      <mdui-icon-delete--outlined slot="icon"></mdui-icon-delete--outlined>
      {{ t('preset-delete') }}
    </mdui-button>
  </div>
</template>

<style scoped lang="scss">
@use '../styles/breakpoints' as bp;

.preset-bar {
  display: flex;
  align-items: center;
  gap: 8px;
  width: 100%;
}

.preset-select {
  flex: 1 1 auto;
  min-width: 140px;
  max-width: 280px;
}

/* The three actions sit on the trailing edge, away from the select: they act on
   the preset the select names, so they belong to the same row but must not read
   as part of the field. */
.preset-bar > mdui-button:first-of-type {
  margin-left: auto;
}

@include bp.compact {
  /* At phone width the select takes the full measure and the actions wrap onto
     their own line — three text buttons beside a select leave it too narrow to
     show a preset name. */
  .preset-bar {
    flex-wrap: wrap;
    gap: 4px;
  }

  .preset-select {
    flex-basis: 100%;
    max-width: none;
  }

  .preset-bar > mdui-button:first-of-type {
    margin-left: 0;
  }
}
</style>
