<i18n>

en:
  settings:
    title: Settings
    outputPath:
      label: "Output folder"
      current: "Current folder"
      none: "Default folder (not set)"
    selectFolder: "Select folder"
    copy: "Copy path"
    clear: "Clear"
    saved: "Saved"
    warning:
      select_error: "Failed to select folder: {msg}"
      copy_error: "Copy failed: please copy manually"
      noBackground: "Set a custom background image first — there is nothing to derive colours from"
      derive_failed: "Could not derive colours from this image"
    background:
      label: "Background image"
      current: "Current image"
      none: "No image selected"
      selectFile: "Select image"
      clear: "Clear background"
      saved: "Background saved!"
      cleared: "Background cleared"
    appearance:
      label: "Appearance"
      mode: "Theme"
      light: "Light"
      dark: "Dark"
      auto: "System"
      wallpaperColor: "Colours from wallpaper"
      wallpaperColorTip: "Derives the whole palette from your background image, Material You style. Turn it off to go back to the default blue."
      wallpaperColorDone: "Accent colour derived from the wallpaper: {color}"
    language:
      label: "Language"
      item: "Interface language"
      hint: "Applies right away and is kept for the next launch"
      chinese: "Simplified Chinese"
      english: "English"
    graphics:
      label: "Graphics"
      device: "GPU: {device}, up to {max}x MSAA"
      unknown: "GPU capability unavailable"
zh-CN:
  settings:
    title: 设置
    outputPath:
      label: "输出路径"
      current: "当前文件夹"
      none: "默认目录（未设置）"
    selectFolder: "选择文件夹"
    copy: "复制路径"
    clear: "清除"
    saved: "保存成功！"
    warning:
      select_error: "选择文件夹时出错：{msg}"
      copy_error: "复制失败：请手动复制"
      noBackground: "请先设置自定义背景图，否则没有可取色的来源"
      derive_failed: "无法从这张图片取色（格式或读取失败）"
    background:
      label: "背景图"
      current: "当前图片"
      none: "未选择图片"
      selectFile: "选择图片"
      clear: "清除背景"
      saved: "背景已保存！"
      cleared: "背景已清除"
    appearance:
      label: "外观"
      mode: "主题"
      light: "亮色"
      dark: "深色"
      auto: "跟随系统"
      wallpaperColor: "跟随壁纸取色"
      wallpaperColorTip: "从背景图片中提取主色调，生成整套 Material You 配色。关闭后回到默认的蓝色。"
      wallpaperColorDone: "已从壁纸取色：{color}"
    language:
      label: "语言"
      item: "界面语言"
      hint: "立即生效，下次启动时保持"
      chinese: "简体中文"
      english: "English"
    graphics:
      label: "图形"
      device: "显卡：{device}，最高支持 {max}x MSAA"
      unknown: "无法读取显卡信息"
</i18n>

<script setup lang="ts">
import { ref, computed } from 'vue';
import { useI18n } from 'vue-i18n';
import { open } from '@tauri-apps/plugin-dialog';
import { appConfigDir } from '@tauri-apps/api/path';
import { getOutputPath, setOutputPath, clearOutputPath } from './outputPath';
import { writeText } from '@tauri-apps/plugin-clipboard-manager';

import { changeLocale, toast } from './common';
import {
  type ThemeMode,
  applyThemeMode,
  deriveColorFromWallpaper,
  getThemeMode,
  isWallpaperColorEnabled,
  resetColorScheme,
  setWallpaperColorEnabled,
  BACKGROUND_KEY,
  getDerivedColor,
} from './theme';
import { getMsaaSupport } from './msaa';
import TipSwitch from './components/TipSwitch.vue';

defineOptions({ name: 'SettingsPanel' });

const { t, locale } = useI18n();

const outputPath = ref<string>(getOutputPath());
const backgroundPath = ref<string>(localStorage.getItem(BACKGROUND_KEY) || '');

const themeMode = ref<ThemeMode>(getThemeMode());
const wallpaperColor = ref(isWallpaperColorEnabled());
const derivedColor = ref<string | null>(getDerivedColor());

/** Last path segment — the folders are long enough that the full one is unreadable here. */
function baseName(path: string): string {
  return path.split(/[\\/]/).filter(Boolean).pop() || path;
}

const backgroundName = computed(() =>
  backgroundPath.value ? baseName(backgroundPath.value) : '',
);

/* The recording config probes the same command; `getMsaaSupport` caches that one probe,
   so printing the adapter here costs nothing extra on the machines that visit both. */
const gpuDevice = ref('');
const maxMsaa = ref(1);

getMsaaSupport().then((support) => {
  if (!support) return;
  gpuDevice.value = support.device;
  maxMsaa.value = support.counts[support.counts.length - 1] ?? 1;
});

const gpuText = computed(() =>
  gpuDevice.value
    ? t('settings.graphics.device', { device: gpuDevice.value, max: maxMsaa.value })
    : t('settings.graphics.unknown'),
);

function onThemeModeChange(e: Event) {
  const mode = (e.target as HTMLElement & { value?: string }).value as ThemeMode;
  if (!mode || mode === themeMode.value) return;
  themeMode.value = mode;
  applyThemeMode(mode);
}

/* `changeLocale` folds every Chinese variant onto `zh-CN`, so this component only
   ever has two states to show — and it reads the active one from i18n rather than
   from storage, so the group follows a switch made anywhere else. */
const uiLocale = computed(() => (locale.value === 'en' ? 'en' : 'zh-CN'));

function onLocaleChange(e: Event) {
  const next = (e.target as HTMLElement & { value?: string }).value;
  if (!next || next === uiLocale.value) return;
  // Writes storage, the document language, mdui's own strings and moment's; every
  // `<i18n>` block in the app follows its composer, so no reload is needed.
  changeLocale(next);
}

async function onWallpaperColorChange(enabled: boolean) {
  wallpaperColor.value = enabled;
  setWallpaperColorEnabled(enabled);
  if (!enabled) {
    resetColorScheme();
    derivedColor.value = null;
    return;
  }
  if (!backgroundPath.value) {
    toast(t('settings.warning.noBackground'), 'warning');
    return;
  }
  const hex = await deriveColorFromWallpaper(backgroundPath.value);
  derivedColor.value = hex;
  if (hex) toast(t('settings.appearance.wallpaperColorDone', { color: hex }), 'success');
  else toast(t('settings.warning.derive_failed'), 'warning');
}

/* Picking a folder is the save: with no field to type into there is nothing to confirm
   afterwards, so the pick lands in storage immediately and the row re-reads it. */
async function selectFolder() {
  try {
    const selected = await open({ directory: true, multiple: false, defaultPath: await appConfigDir() });
    if (selected === null) return;
    setOutputPath(Array.isArray(selected) ? selected[0] : selected);
    outputPath.value = getOutputPath();
    toast(t('settings.saved'), 'success');
  } catch (err: any) {
    toast(t('settings.warning.select_error', { msg: err.message || String(err) }), 'warning');
  }
}

async function copyPath() {
  if (!outputPath.value) return;
  try { await writeText(outputPath.value); toast(t('settings.saved'), 'success'); }
  catch { toast(t('settings.warning.copy_error'), 'warning'); }
}

function clearPath() {
  outputPath.value = '';
  clearOutputPath();
}

async function selectBackground() {
  try {
    const selected = await open({ multiple: false, filters: [{ name: 'Image', extensions: ['jpg', 'jpeg', 'png', 'webp', 'bmp'] }], defaultPath: await appConfigDir() });
    if (selected === null) return;
    const path = Array.isArray(selected) ? selected[0] : selected;
    backgroundPath.value = path as string;
    await saveBackground();
  } catch (err: any) { console.error('Failed to select background:', err); }
}

async function saveBackground() {
  if (backgroundPath.value) localStorage.setItem(BACKGROUND_KEY, backgroundPath.value);
  else localStorage.removeItem(BACKGROUND_KEY);
  window.dispatchEvent(new CustomEvent('customBackgroundChanged', { detail: backgroundPath.value }));
  if (wallpaperColor.value && backgroundPath.value) {
    const hex = await deriveColorFromWallpaper(backgroundPath.value);
    derivedColor.value = hex;
    if (!hex) toast(t('settings.warning.derive_failed'), 'warning');
  }
  toast(t('settings.background.saved'), 'success');
}

function clearBackground() {
  backgroundPath.value = '';
  localStorage.removeItem(BACKGROUND_KEY);
  window.dispatchEvent(new CustomEvent('customBackgroundChanged', { detail: null }));
  resetColorScheme();
  toast(t('settings.background.cleared'), 'success');
}
</script>

<template>
  <div class="settings-container">
    <div class="settings-scroll">
      <h1 class="page-title md3-headline">{{ t('settings.title') }}</h1>

      <!-- Appearance Section -->
      <div class="section">
        <div class="section-header">
          <mdui-icon-palette--outlined class="section-icon"></mdui-icon-palette--outlined>
          <span class="section-title">{{ t('settings.appearance.label') }}</span>
        </div>
        <div class="section-card">
          <div class="setting-item">
            <div class="item-text">
              <span class="item-label">{{ t('settings.appearance.mode') }}</span>
            </div>
            <mdui-segmented-button-group
              selects="single"
              :value="themeMode"
              @change="onThemeModeChange">
              <mdui-segmented-button value="light">
                <mdui-icon-light-mode slot="icon"></mdui-icon-light-mode>
                {{ t('settings.appearance.light') }}
              </mdui-segmented-button>
              <mdui-segmented-button value="dark">
                <mdui-icon-dark-mode slot="icon"></mdui-icon-dark-mode>
                {{ t('settings.appearance.dark') }}
              </mdui-segmented-button>
              <mdui-segmented-button value="auto">
                <mdui-icon-brightness-auto slot="icon"></mdui-icon-brightness-auto>
                {{ t('settings.appearance.auto') }}
              </mdui-segmented-button>
            </mdui-segmented-button-group>
          </div>
          <mdui-divider></mdui-divider>
          <div class="setting-item">
            <div class="item-text">
              <span class="item-label">{{ t('settings.appearance.wallpaperColor') }}</span>
              <span class="item-hint">{{ t('settings.appearance.wallpaperColorTip') }}</span>
              <span v-if="wallpaperColor && derivedColor" class="item-hint derived-color">
                <i class="derived-dot" :style="{ background: derivedColor }" aria-hidden="true"></i>{{ derivedColor }}
              </span>
            </div>
            <TipSwitch
              :model-value="wallpaperColor"
              :label="t('settings.appearance.wallpaperColor')"
              hide-label
              @update:model-value="onWallpaperColorChange" />
          </div>
        </div>
      </div>

      <!-- Language Section -->
      <div class="section">
        <div class="section-header">
          <mdui-icon-language--outlined class="section-icon"></mdui-icon-language--outlined>
          <span class="section-title">{{ t('settings.language.label') }}</span>
        </div>
        <div class="section-card">
          <div class="setting-item">
            <div class="item-text">
              <span class="item-label">{{ t('settings.language.item') }}</span>
              <span class="item-hint">{{ t('settings.language.hint') }}</span>
            </div>
            <mdui-segmented-button-group
              selects="single"
              :value="uiLocale"
              :aria-label="t('settings.language.item')"
              @change="onLocaleChange">
              <!-- Each option names itself in its own language, so the choice stays
                   readable whatever the interface is currently showing. -->
              <mdui-segmented-button value="en">English</mdui-segmented-button>
              <mdui-segmented-button value="zh-CN">简体中文</mdui-segmented-button>
            </mdui-segmented-button-group>
          </div>
        </div>
      </div>

      <!-- Output Path Section -->
      <div class="section">
        <div class="section-header">
          <mdui-icon-folder-open--outlined class="section-icon"></mdui-icon-folder-open--outlined>
          <span class="section-title">{{ t('settings.outputPath.label') }}</span>
        </div>
        <div class="section-card">
          <div class="setting-item">
            <div class="item-text">
              <span class="item-label">{{ t('settings.outputPath.current') }}</span>
              <span class="item-hint value-text" :class="{ 'is-empty': !outputPath }">
                {{ outputPath || t('settings.outputPath.none') }}
              </span>
            </div>
          </div>
          <div class="setting-actions">
            <mdui-button variant="tonal" @click="selectFolder">
              <mdui-icon-folder-open--outlined slot="icon"></mdui-icon-folder-open--outlined>
              {{ t('settings.selectFolder') }}
            </mdui-button>
            <div class="action-spacer"></div>
            <mdui-button variant="text" :disabled="!outputPath" @click="copyPath">
              <mdui-icon-content-copy slot="icon"></mdui-icon-content-copy>
              {{ t('settings.copy') }}
            </mdui-button>
            <mdui-button variant="text" :disabled="!outputPath" @click="clearPath">
              <mdui-icon-close slot="icon"></mdui-icon-close>
              {{ t('settings.clear') }}
            </mdui-button>
          </div>
        </div>
      </div>

      <!-- Background Section -->
      <div class="section">
        <div class="section-header">
          <mdui-icon-image--outlined class="section-icon"></mdui-icon-image--outlined>
          <span class="section-title">{{ t('settings.background.label') }}</span>
        </div>
        <div class="section-card">
          <div class="setting-item">
            <div class="item-text">
              <span class="item-label">{{ t('settings.background.current') }}</span>
              <span class="item-hint value-text" :class="{ 'is-empty': !backgroundName }">
                {{ backgroundName || t('settings.background.none') }}
              </span>
            </div>
          </div>
          <div class="setting-actions">
            <mdui-button variant="tonal" @click="selectBackground">
              <mdui-icon-image--outlined slot="icon"></mdui-icon-image--outlined>
              {{ t('settings.background.selectFile') }}
            </mdui-button>
            <div class="action-spacer"></div>
            <mdui-button variant="text" :disabled="!backgroundPath" @click="clearBackground">
              <mdui-icon-close slot="icon"></mdui-icon-close>
              {{ t('settings.background.clear') }}
            </mdui-button>
          </div>
        </div>
      </div>

      <!-- Graphics Section -->
      <div class="section">
        <div class="section-header">
          <mdui-icon-memory--outlined class="section-icon"></mdui-icon-memory--outlined>
          <span class="section-title">{{ t('settings.graphics.label') }}</span>
        </div>
        <div class="section-card">
          <div class="setting-item">
            <div class="item-text">
              <!-- The card the recording config would have printed here; it is machine
                   information, so it is prose rather than a path and stays off the
                   monospace `.value-text` treatment. -->
              <span class="item-hint">{{ gpuText }}</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped lang="scss">
@use './styles/breakpoints' as bp;
@use './styles/motion' as mo;

.derived-color {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-family: monospace;
}

.derived-dot {
  width: 12px;
  height: 12px;
  border-radius: 50%;
  border: 1px solid rgba(var(--mdui-color-outline), 0.6);
}

/* A folder or file instead of prose: monospace keeps the path scannable and
   `anywhere` lets a long one wrap instead of pushing the card wider than the page. */
.value-text {
  font-family: 'Roboto Mono', 'Consolas', monospace;
  overflow-wrap: anywhere;
}

.value-text.is-empty {
  font-family: inherit;
  opacity: 0.7;
}

.settings-container {
  width: 100%;
  max-width: 720px;
  margin: 0 auto;
  height: 100vh;
  display: flex;
  flex-direction: column;
}

.settings-scroll {
  flex: 1;
  overflow-y: auto;
  padding: 24px;
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.page-title {
  color: rgb(var(--mdui-color-on-surface));
  margin: 0 0 16px 0;
}

/* ===== Section ===== */
.section {
  display: flex;
  flex-direction: column;
  gap: 0;
  /* Sections are flex items of the scrolling `.settings-scroll`, which squeezes them
     to fit the viewport; without this they would shrink instead of scrolling. */
  flex-shrink: 0;

  /* Sections rise in sequence as the page appears. */
  @include mo.enter-rise(10px);
  @include mo.stagger(6, 45ms, 40ms);
}

.section-header {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 16px;
}

.section-icon {
  font-size: 1.25rem;
  color: rgb(var(--mdui-color-primary));
}

.section-title {
  font-size: var(--mdui-typescale-title-small-size);
  font-weight: var(--mdui-typescale-title-small-weight);
  color: rgb(var(--mdui-color-primary));
}

.section-card {
  background-color: rgb(var(--mdui-color-surface-container-low));
  border-radius: var(--mdui-shape-corner-extra-large);
  padding: 0;
  overflow: hidden;
}

/* ===== Setting Item ===== */
.setting-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 16px 20px;
  min-height: 56px;
}

.setting-item.item-block {
  flex-direction: column;
  align-items: stretch;
}

.item-text {
  display: flex;
  flex-direction: column;
  gap: 2px;
  flex: 1;
  min-width: 0;
}

.item-label {
  font-size: var(--mdui-typescale-body-large-size);
  line-height: var(--mdui-typescale-body-large-line-height);
  color: rgb(var(--mdui-color-on-surface));
}

.item-hint {
  font-size: var(--mdui-typescale-body-small-size);
  line-height: var(--mdui-typescale-body-small-line-height);
  color: rgb(var(--mdui-color-on-surface-variant));
  min-width: 0;
}

/* ===== Actions ===== */
.setting-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 16px 16px;
  flex-wrap: wrap;
}

.action-spacer {
  flex: 1;
  min-width: 8px;
}

/* ===== Responsive ===== */
@include bp.compact {
  .settings-scroll { padding: 16px; }
  .setting-item { padding: 12px 16px; }
  .setting-actions { padding: 8px 16px 12px; }
  .action-spacer { display: none; }
}
</style>
