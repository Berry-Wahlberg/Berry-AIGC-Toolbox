<script setup lang="ts">
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { t } from "../i18n";
import AppIcon from "./AppIcon.vue";
import type { Folder, ImageFile } from "../types";

const props = defineProps<{
  open: boolean;
  mode: "move" | "copy" | "trash";
  files: ImageFile[];
  folders: Folder[];
}>();

const emit = defineEmits<{
  (e: "close"): void;
  (e: "completed"): void;
}>();

// Eligible destination folders exclude external read-only linked folders
const eligibleFolders = computed(() =>
  props.folders.filter((f) => f.folder_type !== "link")
);

const selectedFolderId = ref<number | null>(eligibleFolders.value[0]?.id ?? null);
const isProcessing = ref(false);
const errorMessage = ref<string | null>(null);

// Detect if any selected source file belongs to a read-only linked folder
const hasLinkedSourceFiles = computed(() =>
  props.files.some((file) => {
    const f = props.folders.find((folder) => folder.id === file.folder_id);
    return f && f.folder_type === "link";
  })
);

const isMoveBlocked = computed(
  () => props.mode === "move" && hasLinkedSourceFiles.value
);

const modalTitle = computed(() => {
  switch (props.mode) {
    case "move":
      return `${t.value.fileOpModal.moveTitle} (${props.files.length})`;
    case "copy":
      return `${t.value.fileOpModal.copyTitle} (${props.files.length})`;
    case "trash":
      return `${t.value.fileOpModal.trashTitle} (${props.files.length})`;
  }
});

async function handleConfirm() {
  if (isMoveBlocked.value) return;
  isProcessing.value = true;
  errorMessage.value = null;

  try {
    const filePaths = props.files.map((f) => f.path);
    if (props.mode === "move") {
      if (selectedFolderId.value === null) return;
      await invoke("move_files", {
        filePaths,
        targetFolderId: selectedFolderId.value,
      });
    } else if (props.mode === "copy") {
      if (selectedFolderId.value === null) return;
      await invoke("copy_files", {
        filePaths,
        targetFolderId: selectedFolderId.value,
      });
    } else if (props.mode === "trash") {
      await invoke("trash_files", {
        filePaths,
      });
    }
    emit("completed");
    emit("close");
  } catch (err: any) {
    errorMessage.value = String(err);
  } finally {
    isProcessing.value = false;
  }
}
</script>

<template>
  <div v-if="open" class="modal-backdrop" @click.self="emit('close')" v-dialog="() => emit('close')">
    <div class="modal-container">
      <div class="modal-header">
        <div class="modal-title-wrap">
          <span class="modal-icon">
            <AppIcon :name="mode === 'trash' ? 'trash' : mode === 'move' ? 'folderOpen' : 'file'" :size="18" />
          </span>
          <h2>{{ modalTitle }}</h2>
        </div>
        <button class="close-btn" @click="emit('close')" :title="t.fileOpModal.cancel"><AppIcon name="close" :size="14" /></button>
      </div>

      <div class="modal-body">
        <div v-if="errorMessage" class="error-banner">
          {{ errorMessage }}
        </div>

        <div v-if="isMoveBlocked" class="warning-banner">
          <AppIcon name="alert" :size="14" /> {{ t.fileOpModal.linkedReadOnlyWarning }}
        </div>

        <div v-if="mode === 'trash'" class="trash-warning">
          <p>{{ t.fileOpModal.trashWarning }}</p>
          <p class="trash-subtext">{{ t.fileOpModal.trashSubtext }}</p>
        </div>

        <div v-else class="folder-select-section">
          <label class="section-label">{{ t.fileOpModal.selectDest }}</label>
          <div class="folder-options">
            <div
              v-for="folder in folders"
              :key="folder.id"
              class="folder-option"
              :class="{
                selected: selectedFolderId === folder.id,
                disabled: folder.folder_type === 'link',
              }"
              @click="folder.folder_type !== 'link' && (selectedFolderId = folder.id)"
            >
              <div class="folder-radio">
                <input
                  type="radio"
                  :value="folder.id"
                  :checked="selectedFolderId === folder.id"
                  :disabled="folder.folder_type === 'link'"
                  name="destination-folder"
                />
              </div>
              <div class="folder-text">
                <div class="folder-name">
                  {{ folder.path.split(/[\\/]/).pop() || folder.path }}
                  <span v-if="folder.folder_type === 'link'" class="folder-badge-link">
                    {{ t.fileOpModal.linkedFolderDisabled }}
                  </span>
                </div>
                <div class="folder-path" :title="folder.path">{{ folder.path }}</div>
              </div>
            </div>
          </div>
        </div>

        <!-- Files Preview List -->
        <div class="file-list-preview">
          <div class="preview-header">{{ t.view.files }} ({{ files.length }}):</div>
          <div class="file-chips">
            <span v-for="f in files.slice(0, 10)" :key="f.path" class="file-chip" :title="f.path">
              {{ f.path.split(/[\\/]/).pop() }}
            </span>
            <span v-if="files.length > 10" class="file-chip more-chip">
              +{{ files.length - 10 }} more
            </span>
          </div>
        </div>
      </div>

      <div class="modal-footer">
        <button type="button" class="btn btn-secondary" :disabled="isProcessing" @click="emit('close')">
          {{ t.fileOpModal.cancel }}
        </button>
        <button
          type="button"
          class="btn"
          :class="mode === 'trash' ? 'btn-danger' : 'btn-primary'"
          :disabled="isProcessing || (mode !== 'trash' && selectedFolderId === null) || isMoveBlocked"
          @click="handleConfirm"
        >
          {{ isProcessing ? t.fileOpModal.processing : mode === 'trash' ? t.fileOpModal.trashBtn : mode === 'move' ? t.fileOpModal.moveBtn : t.fileOpModal.copyBtn }}
        </button>
      </div>
    </div>
  </div>
</template>

<style scoped>
.modal-backdrop {
  position: fixed;
  inset: 0;
  background: var(--om-scrim);
  backdrop-filter: blur(4px);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1300;
}

.modal-container {
  background: var(--om-bg-raised);
  border: 1px solid var(--om-line-rule);
  border-radius: var(--om-radius-lg);
  width: 90%;
  max-width: 540px;
  max-height: 85vh;
  display: flex;
  flex-direction: column;
  box-shadow: 0 12px 36px var(--om-shadow);
  color: var(--color-text-primary);
}

.modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 16px 20px;
  border-bottom: 1px solid var(--border-color, var(--om-line-strong));
}

.modal-title-wrap {
  display: flex;
  align-items: center;
  gap: 10px;
}

.modal-icon {
  display: inline-flex;
  align-items: center;
  color: var(--om-text-secondary);
}

.modal-header h2 {
  font-size: 1.1rem;
  font-weight: 600;
  margin: 0;
}

.close-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 22px;
  height: 22px;
  background: none;
  border: none;
  color: var(--om-text-secondary);
  cursor: pointer;
  border-radius: var(--om-radius-sm);
}

.close-btn:hover {
  color: var(--color-text-primary);
  background: var(--color-bg-hover);
}

.modal-body {
  padding: 18px 20px;
  overflow-y: auto;
  display: flex;
  flex-direction: column;
  gap: 14px;
}

.error-banner {
  background: color-mix(in srgb, var(--om-status-danger) 15%, transparent);
  border: 1px solid color-mix(in srgb, var(--om-status-danger) 40%, transparent);
  color: var(--om-status-danger);
  padding: 8px 12px;
  border-radius: var(--om-radius-sm);
  font-size: 0.85rem;
}

.warning-banner {
  display: flex;
  align-items: center;
  gap: var(--om-space-3);
  background: color-mix(in srgb, var(--om-signal-value) 15%, transparent);
  border: 1px solid color-mix(in srgb, var(--om-signal-value) 40%, transparent);
  color: var(--om-signal-value);
  padding: var(--om-space-4) var(--om-space-5);
}

.trash-warning p {
  margin: 0 0 6px 0;
  font-size: 0.95rem;
  line-height: 1.4;
}

.trash-subtext {
  font-size: 0.82rem;
  color: var(--color-text-secondary);
}

.folder-select-section {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.section-label {
  font-size: 0.85rem;
  color: var(--color-text-secondary);
  font-weight: 500;
}

.folder-options {
  display: flex;
  flex-direction: column;
  gap: 6px;
  max-height: 200px;
  overflow-y: auto;
}

.folder-option {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 12px;
  background: var(--bg-card, var(--om-bg-raised));
  border: 1px solid var(--border-color, var(--om-line-rule));
  border-radius: var(--om-radius-md);
  cursor: pointer;
  transition: background-color var(--om-dur-micro) var(--om-ease-standard), color var(--om-dur-micro) var(--om-ease-standard);
}

.folder-option:hover {
  border-color: var(--om-signal-action);
}

.folder-option.selected {
  background: color-mix(in srgb, var(--om-signal-action) 15%, transparent);
  border-color: var(--om-signal-action);
}

.folder-option.disabled {
  opacity: 0.55;
  cursor: not-allowed;
  border-color: color-mix(in srgb, var(--om-text-primary) 8%, transparent);
  background: color-mix(in srgb, var(--om-text-primary) 2%, transparent);
}

.folder-option.disabled:hover {
  border-color: color-mix(in srgb, var(--om-text-primary) 8%, transparent);
}

.folder-badge-link {
  font-size: 0.72rem;
  color: var(--om-signal-value);
  margin-left: 6px;
  font-weight: normal;
}

.folder-text {
  min-width: 0;
  flex: 1;
}

.folder-name {
  font-weight: 500;
  font-size: 0.9rem;
  color: var(--color-text-primary);
}

.folder-path {
  font-size: 0.75rem;
  color: var(--color-text-secondary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.file-list-preview {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.preview-header {
  font-size: 0.8rem;
  color: var(--color-text-secondary);
}

.file-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
  max-height: 90px;
  overflow-y: auto;
}

.file-chip {
  font-size: 0.75rem;
  background: var(--color-bg-hover);
  padding: 3px 7px;
  border-radius: var(--om-radius-sm);
  color: var(--color-text-secondary);
  white-space: nowrap;
  max-width: 160px;
  overflow: hidden;
  text-overflow: ellipsis;
}

.more-chip {
  background: color-mix(in srgb, var(--om-signal-action) 20%, transparent);
  color: var(--om-content-cyan-on-dark);
}

.modal-footer {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
  padding: 14px 20px;
  border-top: 1px solid var(--border-color, var(--om-line-strong));
}

.btn {
  padding: 7px 16px;
  border-radius: var(--om-radius-sm);
  font-size: 0.88rem;
  font-weight: 500;
  cursor: pointer;
  transition: background-color var(--om-dur-micro) var(--om-ease-standard), color var(--om-dur-micro) var(--om-ease-standard);
  border: none;
}

.btn-secondary {
  background: var(--color-bg-hover);
  color: var(--color-text-primary);
}

.btn-secondary:hover {
  background: var(--color-bg-active);
  color: var(--color-text-primary);
}

.btn-primary {
  background: var(--om-signal-action);
  color: var(--color-on-accent);
}

.btn-primary:hover:not(:disabled) {
  background: var(--om-signal-action);
}

.btn-danger {
  background: var(--om-status-danger);
  color: var(--color-on-accent);
}

.btn-danger:hover:not(:disabled) {
  background: var(--om-status-danger);
}

.btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
</style>
