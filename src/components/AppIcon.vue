<script setup lang="ts">
import { computed } from "vue";
import { iconPaths, type IconName } from "../utils/icons";

const props = withDefaults(
  defineProps<{
    name: IconName;
    size?: number | string;
    strokeWidth?: number;
    /** Fill the path as well as stroke it — for state, never for decoration. */
    filled?: boolean;
  }>(),
  { size: undefined, strokeWidth: 1.75, filled: false },
);

const dimension = computed(() =>
  typeof props.size === "number" ? `${props.size}px` : props.size ?? "1em",
);
</script>
<template>
  <svg
    class="app-icon"
    viewBox="0 0 24 24"
    :width="dimension"
    :height="dimension"
    fill="none"
    stroke="currentColor"
    :stroke-width="strokeWidth"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
    focusable="false"
  >
    <path :d="iconPaths[name]" :fill="filled ? 'currentColor' : 'none'" />
  </svg>
</template>
<style scoped>
.app-icon { display: inline-block; vertical-align: -0.125em; flex-shrink: 0; }
</style>
