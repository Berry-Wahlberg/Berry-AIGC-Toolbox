<script setup lang="ts">
import { useId } from "vue";
import { t } from "../i18n";
import type { AppTheme } from "../utils/theme";
defineProps<{ modelValue: AppTheme }>();
const emit = defineEmits<{ "update:modelValue": [theme: AppTheme] }>();
const name = useId();
const choices = [
  // Swatches read the token layer, so a swatch can never disagree with the
  // theme it previews. Violet is retired: a stored preference degrades to the
  // brand default, so it is not offered as a choice.
  { theme: "system", label: "themeSystem", colors: ["var(--om-paper-200)", "var(--om-bg-panel)", "var(--om-cyan-500)"] },
  { theme: "midnight", label: "themeMidnight", colors: ["var(--om-graphite-950)", "var(--om-bg-raised)", "var(--om-cyan-500)"] },
  { theme: "graphite", label: "themeGraphite", colors: ["var(--om-bg-raised)", "var(--om-line-strong)", "var(--om-text-secondary)"] },
  { theme: "light", label: "themeLight", colors: ["var(--om-bg-raised)", "var(--om-line-rule)", "var(--om-cyan-700)"] },
] as const;
</script>
<template>
  <div class="theme-picker" role="radiogroup" :aria-label="t.settingsSearch.themePreview">
    <label v-for="choice in choices" :key="choice.theme" class="theme-choice" :class="{ selected: modelValue === choice.theme }">
      <input type="radio" :name="name" :value="choice.theme" :checked="modelValue === choice.theme" @change="emit('update:modelValue', choice.theme)" />
      <span class="theme-swatch" aria-hidden="true" :style="{ background: choice.colors[0] }"><span :style="{ background: choice.colors[1] }"></span><i :style="{ background: choice.colors[2] }"></i></span>
      <span>{{ t.settings[choice.label] }}</span>
    </label>
  </div>
</template>
<style scoped>
.theme-picker { display: flex; flex-wrap: wrap; gap: 8px; width: 100%; }
.theme-choice { position: relative; display: flex; align-items: center; flex-direction: column; gap: 7px; padding: 8px; border: 1px solid var(--border-color-strong); border-radius: var(--om-radius-md); cursor: pointer; font-size: .73rem; color: var(--color-text-primary); min-width: 64px; }
.theme-choice input { position: absolute; width: 1px; height: 1px; opacity: 0; }
.theme-choice.selected { border-color: var(--color-accent); background: var(--color-bg-active); }
.theme-choice:focus-within { outline: 2px solid var(--om-line-focus); outline-offset: 2px; }
.theme-swatch { width: 56px; height: 36px; border: 1px solid var(--om-line-strong); border-radius: var(--om-radius-sm); display: flex; overflow: hidden; }
.theme-swatch > span { width: 16px; }
.theme-swatch i { width: 20px; height: 5px; margin: 9px 0 0 8px; border-radius: var(--om-radius-xs); }
</style>
