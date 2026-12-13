<script setup lang="ts">
import { computed } from "vue";
import mark from "../assets/brand/omera-mark.svg";
import markCompact from "../assets/brand/omera-mark-compact.svg";

/** The Omera mark. Below 40 px the compact variant is mandatory: the standard
 * gap rasterises to under two pixels and the four cells merge
 * (docs/VISUAL_IDENTITY.md §1.2). Clear space is 0.25 × the mark height. */
const props = withDefaults(defineProps<{ size?: number }>(), { size: 18 });

const source = computed(() => (props.size < 40 ? markCompact : mark));
</script>
<template>
  <img
    :src="source"
    alt="Omera"
    :width="size"
    :height="size"
    class="brand-mark"
    decoding="async"
  />
</template>
<style scoped>
.brand-mark { display: block; flex-shrink: 0; object-fit: contain; }
</style>
