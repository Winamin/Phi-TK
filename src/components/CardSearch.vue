<i18n>
en:
  search: Search

zh-CN:
  search: 搜索

</i18n>

<script setup lang="ts">
import { nextTick, ref } from 'vue';
import { useI18n } from 'vue-i18n';
import MdTextField from './md/MdTextField.vue';

const { t } = useI18n();

const query = defineModel<string>({ default: '' });
const open = ref(false);
const field = ref<InstanceType<typeof MdTextField>>();
const button = ref<HTMLElement>();

async function toggle() {
  if (open.value) {
    open.value = false;
    query.value = '';
    await nextTick();
    button.value?.shadowRoot?.querySelector('button')?.focus();
    return;
  }
  open.value = true;
  await nextTick();
  field.value?.$el.shadowRoot?.querySelector('input')?.focus();
}
</script>

<template>
  <div class="card-search" :class="{ 'is-open': open }">
    <MdTextField ref="field" v-model="query" class="card-search-field" variant="outlined" :placeholder="t('search')" @keydown.esc="toggle" />
    <mdui-button-icon class="card-search-btn" :aria-label="t('search')" :aria-expanded="open" @click="toggle">
      <mdui-icon-search aria-hidden="true"></mdui-icon-search>
    </mdui-button-icon>
  </div>
</template>

<style scoped>
/* Anchored to the trailing edge, so growing the box stretches it to the left and
   the icon — pinned 40px from the right — reads as sliding from the box's left
   side to its right. */
.card-search {
  position: relative;
  flex: 0 0 auto;
  width: 40px;
  height: 40px;
  margin-left: auto;
  transition: width var(--app-motion-duration-spatial-slow) var(--app-motion-spring-spatial-slow);
}

.card-search.is-open {
  width: 200px;
}

.card-search-field {
  position: absolute;
  inset: 0;
  opacity: 0;
  pointer-events: none;
  transition: opacity var(--app-motion-duration-effects-fast) var(--app-motion-spring-effects-fast);
}

.card-search.is-open .card-search-field {
  opacity: 1;
  pointer-events: auto;
}

.card-search-field::part(container) {
  border-radius: var(--mdui-shape-corner-small);
}

.card-search-field::part(input) {
  padding-block: 8px;
  padding-right: 40px;
}

.card-search-btn {
  position: absolute;
  top: 50%;
  right: 0;
  transform: translateY(-50%);
}
</style>
