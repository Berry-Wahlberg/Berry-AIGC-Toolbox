<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { t } from "../i18n";
import AppIcon from "./AppIcon.vue";

/**
 * Settings → Capture.
 *
 * Controls the loopback capture endpoint, its pairing tokens and the extension
 * install guide. The listener is off by default; enabling it requires saving
 * settings, which is stated in the panel rather than discovered.
 */
defineProps<{
  /** Saved `capture_enabled` value; changes are applied when Settings saves. */
  enabled: boolean;
  /** Saved port. */
  port: number;
}>();

const emit = defineEmits<{
  "update:enabled": [value: boolean];
  "update:port": [value: number];
}>();

interface PairingView {
  id: number;
  created_at: string;
  revoked_at: string | null;
  last_used_at: string | null;
  active: boolean;
}

interface CaptureStatus {
  enabled: boolean;
  listening: boolean;
  address: string | null;
  port: number;
  min_extension_version: string;
  pairings: PairingView[];
  /** Resolved install folder; null when the platform will not name one. */
  install_folder: string | null;
}

const status = ref<CaptureStatus | null>(null);
const loading = ref(false);
const error = ref("");
const freshToken = ref("");
const copied = ref(false);
const pairing = ref(false);

const downloadUrl = "https://github.com/BerryUIKI/Omera/releases/latest/download/omera-capture.zip";

const listeningLabel = computed(() =>
  status.value?.listening && status.value.address
    ? t.value.captureSettings.captureAddress.replace("{address}", status.value.address)
    : t.value.captureSettings.captureStopped,
);

function formatDate(value: string | null): string {
  if (!value) return "";
  const date = new Date(value);
  return Number.isNaN(date.getTime()) ? value : date.toLocaleString();
}

async function refresh() {
  loading.value = true;
  error.value = "";
  try {
    status.value = await invoke<CaptureStatus>("get_capture_status");
  } catch (e) {
    error.value = String(e);
  } finally {
    loading.value = false;
  }
}

async function createPairing() {
  pairing.value = true;
  error.value = "";
  copied.value = false;
  try {
    freshToken.value = await invoke<string>("create_capture_pairing");
    await refresh();
  } catch (e) {
    error.value = String(e);
  } finally {
    pairing.value = false;
  }
}

async function revoke(id: number) {
  error.value = "";
  try {
    await invoke("revoke_capture_pairing", { id });
    await refresh();
  } catch (e) {
    error.value = String(e);
  }
}

async function copyToken() {
  if (!freshToken.value) return;
  try {
    await navigator.clipboard.writeText(freshToken.value);
    copied.value = true;
  } catch {
    // Clipboard permission can be denied; the token stays selectable in the field.
  }
}

onMounted(() => {
  void refresh();
});
</script>

<template>
  <div class="capture-settings">
    <div class="panel-heading">
      <h4 class="panel-title">{{ t.captureSettings.captureTitle }}</h4>
      <p class="panel-subtitle">{{ t.captureSettings.captureSubtitle }}</p>
    </div>

    <div v-if="error" class="capture-error" role="alert"><AppIcon name="alert" :size="14" /> {{ error }}</div>

    <div
      class="setting-row"
      data-setting-id="captureSettings.captureEnable"
      tabindex="-1"
    >
      <div class="setting-info">
        <span class="row-label">{{ t.captureSettings.captureEnable }}</span>
        <span class="row-desc">{{ t.captureSettings.captureEnableDesc }}</span>
      </div>
      <label class="toggle-switch">
        <input
          type="checkbox"
          :checked="enabled"
          @change="emit('update:enabled', ($event.target as HTMLInputElement).checked)"
        />
        <span class="toggle-slider"></span>
      </label>
    </div>

    <div
      class="setting-row"
      data-setting-id="captureSettings.capturePort"
      tabindex="-1"
    >
      <div class="setting-info">
        <span class="row-label">{{ t.captureSettings.capturePort }}</span>
        <span class="row-desc">{{ t.captureSettings.capturePortDesc }}</span>
      </div>
      <input
        type="number"
        class="select-input capture-port"
        min="1024"
        max="65535"
        :value="port"
        @change="emit('update:port', Number(($event.target as HTMLInputElement).value))"
      />
    </div>

    <p class="capture-status" role="status">
      <span class="capture-dot" :class="{ live: status?.listening }" aria-hidden="true"></span>
      {{ listeningLabel }}
    </p>
    <p class="row-desc capture-min-version">
      {{ t.captureSettings.captureMinVersion.replace("{version}", status?.min_extension_version ?? "0.9.0") }}
    </p>
    <p class="row-desc">{{ t.captureSettings.captureSaveFirst }}</p>

    <div class="capture-section">
      <h5 class="capture-section-title">{{ t.captureSettings.capturePair }}</h5>
      <p class="row-desc">{{ t.captureSettings.capturePairDesc }}</p>
      <div class="capture-token-row">
        <button type="button" class="btn-primary" :disabled="pairing" @click="createPairing">
          {{ t.captureSettings.capturePair }}
        </button>
        <template v-if="freshToken">
          <input
            class="select-input capture-token"
            readonly
            :value="freshToken"
            :aria-label="t.captureSettings.captureTokenOnce"
            @focus="($event.target as HTMLInputElement).select()"
          />
          <button type="button" class="btn-secondary" @click="copyToken">
            {{ copied ? t.captureSettings.captureCopied : t.captureSettings.captureCopy }}
          </button>
        </template>
      </div>
      <p v-if="freshToken" class="row-desc capture-once">{{ t.captureSettings.captureTokenOnce }}</p>
    </div>

    <div class="capture-section" data-setting-id="captureSettings.capturePairings" tabindex="-1">
      <h5 class="capture-section-title">{{ t.captureSettings.capturePairings }}</h5>
      <p v-if="!status?.pairings.length" class="row-desc">
        {{ t.captureSettings.captureNoPairings }}
      </p>
      <ul v-else class="capture-pairing-list">
        <li v-for="item in status.pairings" :key="item.id" class="capture-pairing">
          <div class="capture-pairing-info">
            <span class="capture-badge" :class="item.active ? 'active' : 'revoked'">
              {{ item.active ? t.captureSettings.captureActive : t.captureSettings.captureRevoked }}
            </span>
            <span class="row-desc">
              {{ t.captureSettings.captureCreated.replace("{date}", formatDate(item.created_at)) }}
              · {{ item.last_used_at
                ? t.captureSettings.captureLastUsed.replace("{date}", formatDate(item.last_used_at))
                : t.captureSettings.captureNeverUsed }}
            </span>
          </div>
          <button
            v-if="item.active"
            type="button"
            class="btn-secondary"
            @click="revoke(item.id)"
          >
            {{ t.captureSettings.captureRevoke }}
          </button>
        </li>
      </ul>
    </div>

    <div class="capture-section" data-setting-id="captureSettings.captureInstallTitle" tabindex="-1">
      <h5 class="capture-section-title">{{ t.captureSettings.captureInstallTitle }}</h5>
      <ol class="capture-steps">
        <li>{{ t.captureSettings.captureInstallStep1 }}</li>
        <li>{{ t.captureSettings.captureInstallStep2 }}</li>
        <li>{{ t.captureSettings.captureInstallStep3 }}</li>
      </ol>
      <!-- The resolved path, not a hard-coded one: under the macOS App Sandbox
           ~/Documents is the container's Documents directory, so a literal
           "Documents/Omera Capture" would send users somewhere the app cannot
           read. -->
      <p v-if="status?.install_folder" class="row-desc capture-path">
        {{ t.captureSettings.capturePath.replace("{path}", status.install_folder) }}
      </p>
      <a class="btn-secondary capture-download" :href="downloadUrl" target="_blank" rel="noopener noreferrer">
        {{ t.captureSettings.captureDownload }}
      </a>
    </div>
  </div>
</template>

<style scoped>
.capture-settings { display: flex; flex-direction: column; gap: 12px; }
.capture-error {
  display: flex;
  align-items: center;
  gap: var(--om-space-3);
  padding: var(--om-space-4) var(--om-space-5);
  border-radius: var(--om-radius-md);
  background: color-mix(in srgb, var(--om-status-danger) 12%, transparent);
  color: var(--om-status-danger);
  font-size: var(--om-fs-body-2);
}
.capture-status { display: flex; align-items: center; gap: 6px; font-size: 13px; margin: 0; }
.capture-dot { width: 8px; height: 8px; border-radius: 50%; background: var(--om-bg-hover); }
.capture-dot.live { background: var(--om-status-success); }
.capture-min-version { margin: 0; }
.capture-port { width: 110px; }
.capture-section {
  margin-top: 10px;
  padding-top: 12px;
  border-top: 1px solid var(--border-color, var(--om-line-rule));
}
.capture-section-title { margin: 0 0 6px; font-size: 13px; font-weight: 600; }
.capture-token-row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 8px; }
.capture-token { flex: 1 1 220px; font-family: ui-monospace, monospace; font-size: 12px; }
.capture-once { color: var(--om-signal-value); }
.capture-path { font-family: ui-monospace, monospace; overflow-wrap: anywhere; }
.capture-pairing-list { list-style: none; margin: 8px 0 0; padding: 0; display: flex; flex-direction: column; gap: 8px; }
.capture-pairing { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
.capture-pairing-info { display: flex; align-items: center; gap: 8px; flex-wrap: wrap; }
.capture-badge {
  font-size: 11px;
  padding: 1px 8px;
  border-radius: var(--om-radius-full);
  border: 1px solid currentColor;
}
.capture-badge.active { color: var(--om-status-success); }
.capture-badge.revoked { color: var(--om-text-secondary); }
.capture-steps { margin: 6px 0; padding-left: 18px; font-size: 13px; display: flex; flex-direction: column; gap: 4px; }
.capture-download { align-self: flex-start; margin-top: 6px; text-decoration: none; }
</style>
