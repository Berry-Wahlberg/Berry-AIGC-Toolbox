<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { t } from "../i18n";
import AppIcon from "./AppIcon.vue";
import type { Folder } from "../types";

/**
 * Destination chooser for a paste or drop.
 *
 * Deliberately not a nested dialog: it is a focusable list rendered inline in
 * the capture flow, so a large drop can show progress while the user picks a
 * folder. The Inbox is always the first option, and arrow keys, Home/End and
 * Enter select without a mouse.
 */
const props = defineProps<{
  folders: Folder[];
  /** Destination to preselect, or `null` for the Inbox. */
  modelValue: number | null;
  /** Disables the picker while an import is running. */
  disabled?: boolean;
  /** Remembered default to label, when it differs from the Inbox. */
  rememberedId?: number | null;
}>();

const emit = defineEmits<{
  "update:modelValue": [folderId: number | null];
}>();

type Option = { id: number | null; label: string; hint?: string };

const managedFolders = computed(() =>
  props.folders.filter((folder) => folder.folder_type === "managed"),
);

const options = computed<Option[]>(() => [
  { id: null, label: t.value.capture.destinationInbox, hint: t.value.capture.destinationInboxHint },
  ...managedFolders.value.map((folder) => ({
    id: folder.id,
    label: folderName(folder.path),
    hint: folder.path,
  })),
]);

const remembered = computed(() =>
  props.rememberedId != null && managedFolders.value.some((folder) => folder.id === props.rememberedId)
    ? folderName(managedFolders.value.find((folder) => folder.id === props.rememberedId)!.path)
    : null,
);

const activeIndex = ref(0);
const listRef = ref<HTMLElement | null>(null);
const itemRefs = ref<HTMLElement[]>([]);

function folderName(path: string): string {
  const parts = path.replace(/[\\/]+$/, "").split(/[\\/]/);
  return parts[parts.length - 1] || path;
}

function select(id: number | null) {
  if (props.disabled) return;
  emit("update:modelValue", id);
}

function move(delta: number) {
  const count = options.value.length;
  activeIndex.value = (activeIndex.value + delta + count) % count;
  itemRefs.value[activeIndex.value]?.focus();
}

function onKeydown(event: KeyboardEvent) {
  if (props.disabled) return;
  switch (event.key) {
    case "ArrowDown":
      event.preventDefault();
      move(1);
      break;
    case "ArrowUp":
      event.preventDefault();
      move(-1);
      break;
    case "Home":
      event.preventDefault();
      activeIndex.value = 0;
      itemRefs.value[0]?.focus();
      break;
    case "End":
      event.preventDefault();
      activeIndex.value = options.value.length - 1;
      itemRefs.value[activeIndex.value]?.focus();
      break;
    case "Enter":
    case " ":
      event.preventDefault();
      select(options.value[activeIndex.value]?.id ?? null);
      break;
  }
}

function onFocus(index: number) {
  activeIndex.value = index;
}

onMounted(() => {
  const index = Math.max(
    0,
    options.value.findIndex((option) => option.id === props.modelValue),
  );
  activeIndex.value = index;
});

onUnmounted(() => {
  itemRefs.value = [];
});
</script>

<template>
  <div class="capture-destination">
    <div class="capture-destination-title">{{ t.capture.destination }}</div>
    <div
      ref="listRef"
      class="capture-destination-list"
      role="listbox"
      :aria-label="t.capture.destination"
      :aria-disabled="disabled ? 'true' : undefined"
      @keydown="onKeydown"
    >
      <button
        v-for="(option, index) in options"
        :key="option.id ?? 'inbox'"
        ref="itemRefs"
        type="button"
        role="option"
        class="capture-destination-option"
        :class="{ active: option.id === modelValue }"
        :aria-selected="option.id === modelValue ? 'true' : 'false'"
        :tabindex="index === activeIndex ? 0 : -1"
        :disabled="disabled"
        @focus="onFocus(index)"
        @click="select(option.id)"
      >
        <span class="option-check" aria-hidden="true"><AppIcon v-if="option.id === modelValue" name="check" :size="12" /></span>
        <span class="option-text">
          <span class="option-label">{{ option.label }}</span>
          <span v-if="option.hint" class="option-hint">{{ option.hint }}</span>
        </span>
      </button>
    </div>
    <p v-if="remembered" class="capture-destination-hint">
      {{ t.capture.remembered.replace("{folder}", remembered) }}
    </p>
    <p v-else-if="managedFolders.length === 0" class="capture-destination-hint">
      {{ t.capture.noVault }}
    </p>
  </div>
</template>

<style scoped>
.capture-destination { margin-top: 10px; }
.capture-destination-title {
  font-size: 12px;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.04em;
  color: var(--color-text-secondary, var(--om-text-muted));
  margin-bottom: 6px;
}
.capture-destination-list {
  display: flex;
  flex-direction: column;
  gap: 2px;
  max-height: 220px;
  overflow-y: auto;
  border: 1px solid var(--border-color, var(--om-line-strong));
  border-radius: var(--om-radius-md);
  padding: 4px;
}
.capture-destination-option {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 8px;
  border: 1px solid transparent;
  border-radius: var(--om-radius-sm);
  background: transparent;
  color: inherit;
  text-align: left;
  cursor: pointer;
  font-size: 13px;
}
.capture-destination-option:hover:not(:disabled) {
  background: var(--color-bg-secondary, var(--om-line-rule));
}
.capture-destination-option.active {
  border-color: var(--om-signal-action);
  background: color-mix(in srgb, var(--om-signal-action) 14%, transparent);
}
.capture-destination-option:focus-visible {
  outline: 2px solid var(--om-signal-action);
  outline-offset: 1px;
}
.capture-destination-option:disabled { opacity: 0.6; cursor: default; }
.option-check { width: 14px; height: 14px; display: inline-flex; align-items: center; color: var(--om-signal-action); }
.option-text { display: flex; flex-direction: column; min-width: 0; }
.option-label { font-weight: 500; }
.option-hint {
  font-size: 11px;
  color: var(--color-text-secondary, var(--om-text-muted));
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  direction: rtl;
  text-align: left;
}
.capture-destination-hint { font-size: 12px; color: var(--color-text-secondary, var(--om-text-muted)); margin-top: 6px; }
</style>
