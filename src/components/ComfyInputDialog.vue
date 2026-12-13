<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { t } from "../i18n";
import {
  listComfyImageNodes,
  sendImageToComfyInput,
  type ComfyImageNode,
} from "../utils/generation";

/**
 * "Send as ComfyUI input": pick the node that receives the reference image.
 *
 * The node is never guessed. The list comes from the workflow itself, and a
 * workflow with no image node shows the reason instead of an empty picker.
 */
const props = defineProps<{
  endpoint: string;
  fileId: number;
  fileName: string;
  workflowJson: string;
}>();

const emit = defineEmits<{
  close: [];
  /** Emitted after a successful queue; `message` is ready to show. */
  sent: [message: string];
}>();

const nodes = ref<ComfyImageNode[]>([]);
const chosen = ref("");
const loading = ref(true);
const sending = ref(false);
const error = ref("");

const selected = computed(() => nodes.value.find((node) => node.id === chosen.value) ?? null);

function roleLabel(node: ComfyImageNode): string {
  return node.role === "load" ? t.value.interop.inputLoadRole : t.value.interop.inputReferenceRole;
}

/** "LoadImage · #10 · currently ref.png", so two similar nodes stay distinct. */
function optionLabel(node: ComfyImageNode): string {
  const parts = [`${node.class_type} · #${node.id} · ${roleLabel(node)}`];
  if (node.current) parts.push(t.value.interop.inputCurrent.replace("{value}", node.current));
  return parts.join(" · ");
}

async function load() {
  loading.value = true;
  error.value = "";
  try {
    nodes.value = await listComfyImageNodes(props.workflowJson);
    chosen.value = nodes.value[0]?.id ?? "";
  } catch (e) {
    error.value = String(e);
  } finally {
    loading.value = false;
  }
}

async function send() {
  if (!chosen.value || sending.value) return;
  sending.value = true;
  error.value = "";
  try {
    const answer = await sendImageToComfyInput(props.endpoint, props.fileId, props.workflowJson, chosen.value);
    const name = answer.omera_input || selected.value?.class_type || "";
    emit("sent", t.value.interop.inputSent.replace("{name}", name));
    emit("close");
  } catch (e) {
    error.value = `${t.value.interop.inputFailed}: ${String(e)}`;
  } finally {
    sending.value = false;
  }
}

onMounted(() => {
  void load();
});
</script>

<template>
  <div class="comfy-input-overlay" v-dialog="() => emit('close')" @click.self="emit('close')">
    <section
      class="comfy-input-dialog"
      role="dialog"
      aria-modal="true"
      :aria-label="t.interop.inputTitle"
    >
      <header>
        <h3>{{ t.interop.inputTitle }}</h3>
        <button type="button" :aria-label="t.updater.close" @click="emit('close')">×</button>
      </header>

      <p class="comfy-input-desc">{{ t.interop.inputDesc }}</p>
      <p class="comfy-input-file">{{ fileName }}</p>

      <p v-if="loading" class="comfy-input-note" role="status">{{ t.interop.checking }}</p>
      <p v-else-if="nodes.length === 0" class="comfy-input-error" role="alert">
        {{ t.interop.inputNoNodes }}
      </p>
      <template v-else>
        <label class="comfy-input-field">
          <span>{{ t.interop.inputNode }}</span>
          <select v-model="chosen">
            <option v-for="node in nodes" :key="node.id" :value="node.id">
              {{ optionLabel(node) }}
            </option>
          </select>
        </label>
      </template>

      <p v-if="error" class="comfy-input-error" role="alert">{{ error }}</p>

      <footer>
        <button type="button" class="comfy-input-secondary" @click="emit('close')">
          {{ nodes.length === 0 && !loading ? t.updater.close : t.interop.inputCancel }}
        </button>
        <button
          v-if="nodes.length > 0"
          type="button"
          class="comfy-input-primary"
          :disabled="sending || !chosen"
          @click="send"
        >
          {{ sending ? t.interop.inputSending : t.interop.inputSend }}
        </button>
      </footer>
    </section>
  </div>
</template>

<style scoped>
.comfy-input-overlay {
  position: fixed;
  inset: 0;
  z-index: 2200;
  display: grid;
  place-items: center;
  background: var(--om-scrim);
}
.comfy-input-dialog {
  display: flex;
  flex-direction: column;
  gap: 10px;
  width: min(520px, 92vw);
  padding: 16px;
  background: var(--color-bg-primary);
  color: var(--color-text-primary);
  border: 1px solid var(--border-color);
  border-radius: var(--om-radius-md);
}
header { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
h3 { margin: 0; font-size: 15px; }
header button {
  min-width: 32px;
  min-height: 32px;
  background: var(--color-bg-secondary);
  color: inherit;
  border: 1px solid var(--border-color);
  border-radius: var(--om-radius-sm);
  cursor: pointer;
}
.comfy-input-desc { margin: 0; font-size: 13px; color: var(--color-text-secondary); }
.comfy-input-file {
  margin: 0;
  font-family: ui-monospace, monospace;
  font-size: 12px;
  overflow-wrap: anywhere;
}
.comfy-input-note { margin: 0; font-size: 13px; color: var(--color-text-secondary); }
.comfy-input-error {
  margin: 0;
  padding: 8px 10px;
  border-radius: var(--om-radius-md);
  background: color-mix(in srgb, var(--om-status-danger) 12%, transparent);
  color: var(--om-status-danger);
  font-size: 13px;
}
.comfy-input-field { display: flex; flex-direction: column; gap: 6px; font-size: 13px; }
.comfy-input-field select {
  padding: 7px 9px;
  border: 1px solid var(--border-color);
  border-radius: var(--om-radius-sm);
  background: var(--color-bg-secondary);
  color: inherit;
  font: inherit;
}
footer { display: flex; justify-content: flex-end; gap: 8px; }
.comfy-input-primary,
.comfy-input-secondary {
  padding: 7px 14px;
  border-radius: var(--om-radius-md);
  font: inherit;
  cursor: pointer;
}
.comfy-input-primary { border: none; background: var(--color-accent); color: var(--color-on-accent); font-weight: 600; }
.comfy-input-primary:disabled { opacity: 0.6; cursor: default; }
.comfy-input-secondary { background: var(--color-bg-secondary); color: inherit; border: 1px solid var(--border-color); }
.comfy-input-primary:focus-visible,
.comfy-input-secondary:focus-visible { outline: 2px solid var(--om-line-focus); }
</style>
