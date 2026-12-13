<script setup lang="ts">
import { computed } from "vue";
import { t } from "../i18n";
import AppIcon from "./AppIcon.vue";
import type { CaptureDuplicatePrompt, Folder } from "../types";
import CaptureDestinationPicker from "./CaptureDestinationPicker.vue";

/**
 * The paste/drop flow rendered inside the gallery: destination picker, the
 * duplicate question, and bounded progress for a large drop.
 *
 * Not a `v-dialog`: the flow sits over the gallery rather than inerting the
 * app, so the user can keep browsing while a 50-file drop finishes. Escape and
 * the cancel button both stop it.
 */
/**
 * The flow states this component renders.
 *
 * The paste variant deliberately omits the `File` itself: the component only
 * shows the destination and progress, and the bytes stay in `App.vue`.
 */
type CaptureFlowState =
  | { phase: "destination"; source: "paste"; folderId: number | null }
  | { phase: "destination"; source: "drop"; paths: string[]; folderId: number | null }
  | { phase: "duplicates"; paths: string[]; folderId: number | null; prompts: CaptureDuplicatePrompt[] }
  | { phase: "busy"; folderId: number | null; label: string; completed: number; total: number };

const props = defineProps<{
  state: CaptureFlowState;
  folders: Folder[];
  rememberedId: number | null;
}>();

const emit = defineEmits<{
  chooseDestination: [folderId: number | null];
  chooseDuplicate: [reuseExisting: boolean];
  cancel: [];
  close: [];
}>();

const totalLabel = computed(() =>
  props.state.phase === "duplicates"
    ? t.value.capture.duplicateIntro.replace("{count}", String(props.state.prompts.length))
    : "",
);

const progressPercent = computed(() => {
  if (props.state.phase !== "busy" || props.state.total === 0) return 0;
  return Math.round((props.state.completed / props.state.total) * 100);
});

const samplePrompts = computed(() =>
  props.state.phase === "duplicates" ? props.state.prompts.slice(0, 3) : [],
);
</script>

<template>
  <div class="capture-flow" role="region" :aria-label="t.capture.destination">
    <div class="capture-flow-header">
      <span class="capture-flow-title">
        {{
          state.phase === "duplicates"
            ? t.capture.duplicateTitle
            : state.phase === "busy"
              ? state.label
              : t.capture.destination
        }}
      </span>
      <button
        type="button"
        class="capture-flow-close"
        :aria-label="t.capture.close"
        :disabled="state.phase === 'busy'"
        @click="emit('close')"
      >
        <AppIcon name="close" :size="14" />
      </button>
    </div>

    <template v-if="state.phase === 'destination'">
      <p class="capture-flow-hint">
        {{ state.source === "paste"
          ? t.capture.pasting
          : t.capture.dropImporting.replace("{count}", String(state.paths.length)) }}
      </p>
      <CaptureDestinationPicker
        :folders="folders"
        :model-value="state.folderId"
        :remembered-id="rememberedId"
        @update:model-value="emit('chooseDestination', $event)"
      />
      <div class="capture-flow-actions">
        <button type="button" class="btn-secondary" @click="emit('close')">{{ t.capture.close }}</button>
      </div>
    </template>

    <template v-else-if="state.phase === 'duplicates'">
      <p class="capture-flow-hint">{{ totalLabel }}</p>
      <ul class="capture-duplicate-list">
        <li v-for="prompt in samplePrompts" :key="prompt.index">
          <span class="capture-duplicate-name">{{ prompt.name }}</span>
          <span class="capture-duplicate-path">{{ t.capture.duplicateExisting.replace("{path}", prompt.path) }}</span>
        </li>
      </ul>
      <div class="capture-flow-actions">
        <button type="button" class="btn-primary" @click="emit('chooseDuplicate', true)">
          {{ t.capture.duplicateReuse }}
        </button>
        <button type="button" class="btn-secondary" @click="emit('chooseDuplicate', false)">
          {{ t.capture.duplicateKeep }}
        </button>
      </div>
      <p class="capture-flow-hint">{{ t.capture.duplicateReuseHint }}</p>
    </template>

    <template v-else>
      <div
        class="capture-progress"
        role="progressbar"
        :aria-valuenow="state.completed"
        :aria-valuemin="0"
        :aria-valuemax="state.total"
        :aria-label="state.label"
      >
        <div class="capture-progress-fill" :style="{ width: `${progressPercent}%` }"></div>
      </div>
      <p class="capture-flow-hint">{{ state.completed }} / {{ state.total }}</p>
      <div class="capture-flow-actions">
        <button type="button" class="btn-secondary" @click="emit('cancel')">
          {{ t.capture.cancel }}
        </button>
      </div>
    </template>
  </div>
</template>

<style scoped>
.capture-flow {
  position: absolute;
  right: 16px;
  bottom: 16px;
  z-index: 120;
  width: min(380px, calc(100% - 32px));
  padding: 12px 14px;
  border-radius: var(--om-radius-lg);
  border: 1px solid var(--border-color, var(--om-line-strong));
  background: var(--color-bg-primary, var(--om-bg-panel));
  color: var(--color-text-primary, var(--om-text-primary));
  box-shadow: 0 12px 32px var(--om-shadow);
}
.capture-flow-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 8px;
}
.capture-flow-title { font-weight: 600; font-size: 13px; }
.capture-flow-close {
  background: transparent;
  border: none;
  color: inherit;
  cursor: pointer;
  padding: 2px 4px;
  border-radius: var(--om-radius-sm);
}
.capture-flow-close:disabled { opacity: 0.4; cursor: default; }
.capture-flow-hint {
  margin: 6px 0 0;
  font-size: 12px;
  color: var(--color-text-secondary, var(--om-text-secondary));
}
.capture-flow-actions {
  display: flex;
  gap: 8px;
  justify-content: flex-end;
  margin-top: 10px;
}
.capture-duplicate-list {
  list-style: none;
  margin: 8px 0 0;
  padding: 0;
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-size: 12px;
}
.capture-duplicate-name { font-weight: 500; margin-right: 6px; }
.capture-duplicate-path {
  color: var(--color-text-secondary, var(--om-text-secondary));
  word-break: break-all;
}
.capture-progress {
  height: 6px;
  border-radius: var(--om-radius-full);
  background: var(--om-line-strong);
  overflow: hidden;
}
.capture-progress-fill {
  height: 100%;
  background: var(--om-signal-action);
  transition: width 0.15s ease-out;
}
</style>
