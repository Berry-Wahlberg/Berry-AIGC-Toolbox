<script setup lang="ts">
import { useId } from "vue";
import { t } from "../i18n";
import type { AppTheme } from "../utils/theme";
defineProps<{ modelValue: AppTheme }>();
const emit = defineEmits<{ "update:modelValue": [theme: AppTheme] }>();
const name = useId();
const choices = [
  // Swatches name the depth and the accent each theme resolves to. Violet is
  // retired: a stored preference degrades to the brand default, so it is not
  // offered as a choice.
  { theme: "system", label: "themeSystem", colors: ["#F0F2F5", "#18181D", "#12B5CB"] },
  { theme: "midnight", label: "themeMidnight", colors: ["#0B0B0E", "#1E1E24", "#12B5CB"] },
  { theme: "graphite", label: "themeGraphite", colors: ["#1E1E24", "#33333D", "#94A3B8"] },
  { theme: "light", label: "themeLight", colors: ["#FAFBFC", "#E8EAEF", "#0C6F7C"] },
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
.theme-choice { position: relative; display: flex; align-items: center; flex-direction: column; gap: 7px; padding: 8px; border: 1px solid var(--border-color-strong); border-radius: 8px; cursor: pointer; font-size: .73rem; color: var(--color-text-primary); min-width: 64px; }
.theme-choice input { position: absolute; width: 1px; height: 1px; opacity: 0; }
.theme-choice.selected { border-color: var(--color-accent); background: var(--color-bg-active); }
.theme-choice:focus-within { outline: 2px solid var(--color-accent); outline-offset: 2px; }
.theme-swatch { width: 56px; height: 36px; border: 1px solid var(--om-line-strong); border-radius: 4px; display: flex; overflow: hidden; }
.theme-swatch > span { width: 16px; }
.theme-swatch i { width: 20px; height: 5px; margin: 9px 0 0 8px; border-radius: 2px; }
</style>
