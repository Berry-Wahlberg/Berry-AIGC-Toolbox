<script setup lang="ts">
import { ref } from "vue";
import { currentLocaleSetting, setLocale, SUPPORTED_LOCALES, type LocaleSetting } from "../i18n";
import AppIcon from "./AppIcon.vue";

const open = ref(false);

function select(locale: LocaleSetting) {
  setLocale(locale);
  open.value = false;
}
</script>

<template>
  <div class="lang-selector-wrapper">
    <button
      type="button"
      class="lang-btn"
      :class="{ active: open }"
      title="Change Language"
      @click="open = !open"
    >
      <span class="globe-icon"><AppIcon name="globe" :size="14" /></span>
      <span class="current-lang-text">{{ SUPPORTED_LOCALES.find(l => l.key === currentLocaleSetting)?.label }}</span>
      <span class="arrow-indicator"><AppIcon name="chevronDown" :size="12" /></span>
    </button>

    <div v-if="open" class="lang-menu" @mouseleave="open = false">
      <button
        v-for="item in SUPPORTED_LOCALES"
        :key="item.key"
        type="button"
        class="lang-item"
        :class="{ active: item.key === currentLocaleSetting }"
        @click="select(item.key)"
      >
        <span class="lang-label">{{ item.label }}</span>
        <span v-if="item.key === currentLocaleSetting" class="check"><AppIcon name="check" :size="12" /></span>
      </button>
    </div>
  </div>
</template>

<style scoped>
.lang-selector-wrapper {
  position: relative;
  display: inline-block;
}

.lang-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  background: var(--om-line-rule);
  border: 1px solid var(--om-line-strong);
  border-radius: var(--om-radius-sm);
  padding: 4px 10px;
  color: inherit;
  font-size: 0.82rem;
  font-weight: 500;
  cursor: pointer;
  transition: background-color var(--om-dur-micro) var(--om-ease-standard), color var(--om-dur-micro) var(--om-ease-standard);
}

.lang-btn:hover,
.lang-btn.active {
  background: var(--om-line-rule);
  border-color: var(--om-line-strong);
}

.globe-icon {
  display: inline-flex;
  align-items: center;
}

.arrow-indicator {
  display: inline-flex;
  align-items: center;
  color: var(--om-text-muted);
}

.lang-menu {
  position: absolute;
  top: calc(100% + 4px);
  right: 0;
  background: var(--bg-surface, var(--om-bg-panel));
  border: 1px solid var(--border-color, var(--om-line-strong));
  border-radius: var(--om-radius-md);
  box-shadow: 0 8px 24px var(--om-shadow);
  min-width: 140px;
  z-index: 1500;
  overflow: hidden;
  display: flex;
  flex-direction: column;
  padding: 4px 0;
}

.lang-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 8px 14px;
  background: transparent;
  border: none;
  color: var(--color-text-primary);
  font-size: 0.85rem;
  text-align: left;
  cursor: pointer;
  transition: background 0.1s ease;
}

.lang-item:hover {
  background: var(--color-bg-hover);
  color: var(--color-text-primary);
}

.lang-item.active {
  color: var(--om-content-cyan-on-dark);
  font-weight: 600;
  background: color-mix(in srgb, var(--om-signal-action) 10%, transparent);
}

.check {
  display: inline-flex;
  align-items: center;
  color: var(--om-signal-action);
}
</style>
