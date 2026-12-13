<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { t } from "../i18n";
import AppIcon from "./AppIcon.vue";
import type { PromptKeywordStat, PromptStats } from "../types";

const props = defineProps<{
  open: boolean;
}>();

const emit = defineEmits<{
  close: [];
  "update:open": [value: boolean];
  applySearch: [query: string];
}>();

const loading = ref(false);
const error = ref("");
const stats = ref<PromptStats | null>(null);
const activeTab = ref<"positive" | "negative" | "models" | "samplers">("positive");

async function loadStats() {
  loading.value = true;
  error.value = "";
  stats.value = null;
  try {
    stats.value = await invoke<PromptStats>("get_prompt_insights", { limit: 40 });
  } catch (e) {
    error.value = String(e);
  } finally {
    loading.value = false;
  }
}

function close() {
  emit("close");
  emit("update:open", false);
}

function handleBackdrop(e: MouseEvent) {
  if (e.target === e.currentTarget) {
    close();
  }
}

function handleKeydown(e: KeyboardEvent) {
  if (e.key === "Escape" && props.open) {
    e.stopPropagation();
    close();
  }
}

watch(
  () => props.open,
  (val) => {
    if (val) {
      void loadStats();
      window.addEventListener("keydown", handleKeydown);
    } else {
      window.removeEventListener("keydown", handleKeydown);
    }
  },
  { immediate: true },
);

onMounted(() => {
  if (props.open) {
    window.addEventListener("keydown", handleKeydown);
  }
});

onUnmounted(() => {
  window.removeEventListener("keydown", handleKeydown);
});

const currentItems = computed<PromptKeywordStat[]>(() => {
  if (!stats.value) return [];
  switch (activeTab.value) {
    case "positive":
      return stats.value.top_positive_words;
    case "negative":
      return stats.value.top_negative_words;
    case "models":
      return stats.value.top_models;
    case "samplers":
      return stats.value.top_samplers;
  }
});

const maxCount = computed(() => {
  const items = currentItems.value;
  if (!items.length) return 1;
  return Math.max(...items.map((i) => i.count), 1);
});

function onSelectKeyword(item: PromptKeywordStat) {
  let query = "";
  switch (activeTab.value) {
    case "positive":
      query = item.keyword.includes(" ") ? `prompt:"${item.keyword}"` : `prompt:${item.keyword}`;
      break;
    case "negative":
      query = item.keyword.includes(" ") ? `neg:"${item.keyword}"` : `neg:${item.keyword}`;
      break;
    case "models":
      query = item.keyword.includes(" ") ? `model:"${item.keyword}"` : `model:${item.keyword}`;
      break;
    case "samplers":
      query = item.keyword.includes(" ") ? `sampler:"${item.keyword}"` : `sampler:${item.keyword}`;
      break;
  }
  emit("applySearch", query);
  close();
}
</script>

<template>
  <div
    v-if="open"
    class="stats-backdrop"
    @click="handleBackdrop"
    v-dialog="close"
  >
    <div
      class="stats-dialog"
      role="dialog"
      aria-modal="true"
      :aria-label="t.promptStatsModal.title"
    >
      <!-- Header -->
      <header class="stats-header">
        <div class="header-left">
          <span class="header-icon"><AppIcon name="chart" :size="16" /></span>
          <h2>{{ t.promptStatsModal.title }}</h2>
        </div>
        <div class="header-actions">
          <button
            type="button"
            class="refresh-btn"
            :title="t.promptStatsModal.refresh"
            :disabled="loading"
            @click="loadStats"
          >
            <AppIcon v-if="loading" name="refresh" :size="13" class="is-spinning" />
            <AppIcon v-else name="refresh" :size="13" />
            {{ loading ? t.promptStatsModal.refreshing : t.promptStatsModal.refresh }}
          </button>
          <button
            type="button"
            class="close-btn"
            :title="t.promptStatsModal.close"
            :aria-label="t.promptStatsModal.close"
            @click="close"
          >
            <AppIcon name="close" :size="14" />
          </button>
        </div>
      </header>

      <!-- KPI Summary Cards -->
      <div v-if="stats" class="kpi-grid">
        <div class="kpi-card">
          <div class="kpi-title">{{ t.promptStatsModal.totalAnalyzed }}</div>
          <div class="kpi-value">{{ stats.total_analyzed.toLocaleString() }}</div>
          <div class="kpi-sub">{{ t.view.files }}</div>
        </div>

        <div class="kpi-card">
          <div class="kpi-title">{{ t.promptStatsModal.topPositive }}</div>
          <div class="kpi-value highlight-blue">
            {{ stats.top_positive_words[0]?.keyword || "—" }}
          </div>
          <div class="kpi-sub">
            {{ stats.top_positive_words[0]?.count ? `${stats.top_positive_words[0].count} ${t.promptStatsModal.occurrences}` : "—" }}
          </div>
        </div>

        <div class="kpi-card">
          <div class="kpi-title">{{ t.promptStatsModal.topNegative }}</div>
          <div class="kpi-value highlight-red">
            {{ stats.top_negative_words[0]?.keyword || "—" }}
          </div>
          <div class="kpi-sub">
            {{ stats.top_negative_words[0]?.count ? `${stats.top_negative_words[0].count} ${t.promptStatsModal.occurrences}` : "—" }}
          </div>
        </div>

        <div class="kpi-card">
          <div class="kpi-title">{{ t.promptStatsModal.topModels }}</div>
          <div class="kpi-value highlight-green" :title="stats.top_models[0]?.keyword">
            {{ stats.top_models[0]?.keyword || "—" }}
          </div>
          <div class="kpi-sub">
            {{ stats.top_models[0]?.count ? `${stats.top_models[0].count} ${t.view.files}` : "—" }}
          </div>
        </div>
      </div>

      <!-- Category Tabs -->
      <div class="tab-bar">
        <button
          type="button"
          class="tab-btn"
          :class="{ active: activeTab === 'positive' }"
          @click="activeTab = 'positive'"
        >
          <AppIcon name="sparkles" :size="12" /> {{ t.promptStatsModal.topPositive }}
          <span v-if="stats?.top_positive_words.length" class="tab-badge">
            {{ stats.top_positive_words.length }}
          </span>
        </button>
        <button
          type="button"
          class="tab-btn"
          :class="{ active: activeTab === 'negative' }"
          @click="activeTab = 'negative'"
        >
          <AppIcon name="shield" :size="12" /> {{ t.promptStatsModal.topNegative }}
          <span v-if="stats?.top_negative_words.length" class="tab-badge">
            {{ stats.top_negative_words.length }}
          </span>
        </button>
        <button
          type="button"
          class="tab-btn"
          :class="{ active: activeTab === 'models' }"
          @click="activeTab = 'models'"
        >
          <AppIcon name="box" :size="12" /> {{ t.promptStatsModal.topModels }}
          <span v-if="stats?.top_models.length" class="tab-badge">
            {{ stats.top_models.length }}
          </span>
        </button>
        <button
          type="button"
          class="tab-btn"
          :class="{ active: activeTab === 'samplers' }"
          @click="activeTab = 'samplers'"
        >
          <AppIcon name="sliders" :size="12" /> {{ t.promptStatsModal.topSamplers }}
          <span v-if="stats?.top_samplers.length" class="tab-badge">
            {{ stats.top_samplers.length }}
          </span>
        </button>
      </div>

      <!-- Stats List / Chart Area -->
      <div class="stats-content">
        <div v-if="loading" class="loading-state">
          <div class="spinner"></div>
          <p>{{ t.promptStatsModal.loading }}</p>
        </div>

        <div v-else-if="error" class="error-state">
          <p>{{ error }}</p>
        </div>

        <div v-else-if="currentItems.length === 0" class="empty-state">
          <p>{{ t.promptStatsModal.empty }}</p>
        </div>

        <div v-else class="items-list">
          <div
            v-for="(item, idx) in currentItems"
            :key="item.keyword"
            class="stat-row"
            :title="t.promptStatsModal.searchKeyword"
            @click="onSelectKeyword(item)"
          >
            <div class="stat-rank">{{ idx + 1 }}</div>
            <div class="stat-keyword" :title="item.keyword">{{ item.keyword }}</div>

            <!-- Bar representation -->
            <div class="stat-bar-container">
              <div
                class="stat-bar-fill"
                :class="activeTab"
                :style="{ width: `${Math.max(4, Math.round((item.count / maxCount) * 100))}%` }"
              ></div>
            </div>

            <!-- Rating badge if available -->
            <div v-if="item.avg_rating" class="stat-rating" :title="t.promptStatsModal.avgRating">
              <AppIcon name="star" :size="11" /> {{ item.avg_rating.toFixed(1) }}
            </div>

            <!-- Count badge -->
            <div class="stat-count-badge">
              {{ item.count }}
            </div>

            <button type="button" class="stat-search-hint" :title="t.promptStatsModal.filterLibrary" :aria-label="t.promptStatsModal.filterLibrary">
              <AppIcon name="search" :size="12" />
            </button>
          </div>
        </div>
      </div>

      <!-- Footer -->
      <footer class="stats-footer">
        <span class="footer-tip">
          <AppIcon name="info" :size="12" /> {{ t.promptStatsModal.tip }}
        </span>
        <button type="button" class="btn-done" @click="close">
          {{ t.promptStatsModal.done }}
        </button>
      </footer>
    </div>
  </div>
</template>

<style scoped>
.stats-backdrop {
  position: fixed;
  inset: 0;
  background: var(--om-scrim);
  backdrop-filter: blur(4px);
  z-index: 1050;
  display: flex;
  align-items: center;
  justify-content: center;
}

.stats-dialog {
  width: 900px;
  max-width: 95vw;
  height: 85vh;
  background: var(--om-bg-raised);
  color: var(--om-text-primary);
  border-radius: var(--om-radius-lg);
  border: 1px solid var(--om-line-rule);
  display: flex;
  flex-direction: column;
  box-shadow: 0 16px 48px var(--om-scrim);
  overflow: hidden;
}

.stats-header {
  height: 56px;
  padding: 0 1.25rem;
  border-bottom: 1px solid var(--border-color);
  display: flex;
  align-items: center;
  justify-content: space-between;
  background: var(--color-bg-secondary);
  flex-shrink: 0;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 0.6rem;
}

.header-icon {
  display: inline-flex;
  align-items: center;
  color: var(--om-text-secondary);
}

.stats-header h2 {
  margin: 0;
  font-size: 1.1rem;
  font-weight: 600;
  color: var(--color-text-primary);
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 0.6rem;
}

.refresh-btn {
  display: inline-flex;
  align-items: center;
  gap: var(--om-space-2);
  background: var(--om-bg-inset);
  border: 1px solid var(--om-line-rule);
  color: var(--om-text-secondary);
  font: inherit;
  font-size: var(--om-fs-label);
  height: var(--om-control-height, 30px);
  padding: 0 var(--om-space-5);
  border-radius: var(--om-radius-sm);
  cursor: pointer;
}

.refresh-btn:hover:not(:disabled) {
  background: var(--color-bg-hover);
  color: var(--color-text-primary);
}

.close-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 22px;
  height: 22px;
  background: transparent;
  border: none;
  color: var(--om-text-secondary);
  cursor: pointer;
  border-radius: var(--om-radius-sm);
}

.close-btn:hover {
  color: var(--color-text-primary);
  background: var(--color-bg-hover);
}

.kpi-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 0.75rem;
  padding: 1rem 1.25rem;
  border-bottom: 1px solid var(--border-color);
  background: var(--color-bg-tertiary);
  flex-shrink: 0;
}

.kpi-card {
  background: var(--color-bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: var(--om-radius-md);
  padding: 0.75rem 1rem;
  display: flex;
  flex-direction: column;
}

.kpi-title {
  font-size: 0.75em;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  color: var(--color-text-muted);
}

.kpi-value {
  font-size: 1.25em;
  font-weight: 700;
  margin: 0.25rem 0 0.15rem;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.kpi-sub {
  font-size: 0.72em;
  color: var(--om-text-muted);
}

.highlight-blue {
  color: var(--om-content-cyan-on-dark);
}

.highlight-red {
  color: var(--om-status-danger);
}

.highlight-green {
  color: var(--om-status-success);
}

.tab-bar {
  display: flex;
  gap: 0.5rem;
  padding: 0.75rem 1.25rem;
  border-bottom: 1px solid var(--border-color);
  background: var(--color-bg-secondary);
  flex-shrink: 0;
}

.tab-btn {
  display: flex;
  align-items: center;
  gap: 0.4rem;
  background: transparent;
  border: 1px solid var(--border-color);
  color: var(--color-text-secondary);
  font: inherit;
  font-size: 0.82em;
  font-weight: 500;
  padding: 0.4rem 0.85rem;
  border-radius: var(--om-radius-sm);
  cursor: pointer;
  transition: background-color var(--om-dur-micro) var(--om-ease-standard), color var(--om-dur-micro) var(--om-ease-standard);
}

.tab-btn:hover {
  color: var(--color-text-primary);
  background: var(--color-bg-hover);
}

.tab-btn.active {
  background: var(--om-signal-action);
  border-color: var(--om-signal-action);
  color: var(--color-on-accent);
  font-weight: 600;
}

.tab-badge {
  background: var(--color-bg-tertiary);
  font-size: 0.8em;
  padding: 0.1rem 0.4rem;
  border-radius: var(--om-radius-full);
}

.stats-content {
  flex: 1;
  overflow-y: auto;
  padding: 1rem 1.25rem;
}

.items-list {
  display: flex;
  flex-direction: column;
  gap: 0.4rem;
}

.stat-row {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.45rem 0.75rem;
  background: var(--color-bg-secondary);
  border: 1px solid var(--border-color);
  border-radius: var(--om-radius-sm);
  cursor: pointer;
  transition: background-color var(--om-dur-micro) var(--om-ease-standard), color var(--om-dur-micro) var(--om-ease-standard);
}

.stat-row:hover {
  background: var(--color-bg-hover);
  border-color: color-mix(in srgb, var(--om-signal-action) 40%, transparent);
  transform: translateX(2px);
}

.stat-rank {
  width: 24px;
  font-size: 0.8em;
  font-weight: 600;
  color: var(--color-text-muted);
  text-align: right;
  flex-shrink: 0;
}

.stat-keyword {
  width: 180px;
  font-family: ui-monospace, "Cascadia Code", Consolas, monospace;
  font-size: 0.85em;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  flex-shrink: 0;
}

.stat-bar-container {
  flex: 1;
  height: 8px;
  background: var(--color-bg-tertiary);
  border-radius: var(--om-radius-full);
  overflow: hidden;
}

.stat-bar-fill {
  height: 100%;
  border-radius: var(--om-radius-full);
  transition: width 0.3s ease-out;
}

.stat-bar-fill.positive {
  background: var(--om-signal-action);
}

.stat-bar-fill.negative {
  background: var(--om-status-danger);
}

.stat-bar-fill.models {
  background: var(--om-status-success);
}

.stat-bar-fill.samplers {
  background: var(--om-signal-action);
}

.stat-rating {
  display: inline-flex;
  align-items: center;
  gap: var(--om-space-1);
  font-family: var(--om-font-mono);
  font-size: var(--om-fs-mono-ui);
  color: var(--om-signal-value);
  background: color-mix(in srgb, var(--om-signal-value) 12%, transparent);
  border-radius: var(--om-radius-sm);
  padding: 0 var(--om-space-2);
}

.stat-count-badge {
  font-size: 0.8em;
  font-weight: 600;
  color: var(--color-text-secondary);
  background: var(--color-bg-tertiary);
  padding: 0.15rem 0.55rem;
  border-radius: var(--om-radius-full);
  white-space: nowrap;
  flex-shrink: 0;
  min-width: 36px;
  text-align: center;
}

.stat-search-hint {
  display: inline-flex;
  align-items: center;
  background: transparent;
  border: none;
  color: var(--om-text-muted);
  cursor: pointer;
  padding: 0;
  opacity: 0.5;
  transition: opacity var(--om-dur-micro) var(--om-ease-standard);
}

.stat-row:hover .stat-search-hint {
  opacity: 1;
  color: var(--om-content-cyan-on-dark);
}

.loading-state,
.error-state,
.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 4rem 1rem;
  color: var(--color-text-muted);
  font-size: 0.9em;
}

.spinner {
  width: 28px;
  height: 28px;
  border: 3px solid var(--om-line-rule);
  border-top-color: var(--om-signal-action);
  border-radius: 50%;
  animation: spin 0.8s linear infinite;
  margin-bottom: 1rem;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

.stats-footer {
  height: 52px;
  padding: 0 1.25rem;
  border-top: 1px solid var(--border-color);
  display: flex;
  align-items: center;
  justify-content: space-between;
  background: var(--color-bg-secondary);
  flex-shrink: 0;
}

.footer-tip {
  display: inline-flex;
  align-items: center;
  gap: var(--om-space-2);
  font-size: var(--om-fs-body-2);
  color: var(--om-text-muted);
}

.btn-done {
  background: var(--om-signal-action);
  color: var(--color-on-accent);
  border: none;
  font: inherit;
  font-size: 0.85em;
  font-weight: 600;
  padding: 0.4rem 1.2rem;
  border-radius: var(--om-radius-sm);
  cursor: pointer;
  transition: opacity 0.15s ease;
}

.btn-done:hover {
  opacity: 0.9;
}
</style>
