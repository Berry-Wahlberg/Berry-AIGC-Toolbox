<script setup lang="ts">
import { useNotification } from "../utils/notification";
import AppIcon from "./AppIcon.vue";

const { toasts, dismissToast } = useNotification();
</script>

<template>
  <div v-if="toasts.length > 0" class="toast-container" role="region" aria-live="polite" aria-label="Notifications">
    <transition-group name="toast-fade" tag="div" class="toast-list">
      <div
        v-for="toast in toasts"
        :key="toast.id"
        :class="['toast-card', `toast-${toast.type}`]"
        role="alert"
      >
        <div class="toast-icon">
          <AppIcon v-if="toast.type === 'error'" name="alert" :size="16" />
          <AppIcon v-else-if="toast.type === 'warning'" name="info" :size="16" />
          <AppIcon v-else-if="toast.type === 'success'" name="check" :size="16" />
          <AppIcon v-else name="info" :size="16" />
        </div>
        <div class="toast-body">
          <h4 v-if="toast.title" class="toast-title">{{ toast.title }}</h4>
          <p class="toast-message">{{ toast.message }}</p>
        </div>
        <button
          type="button"
          class="toast-dismiss-btn"
          aria-label="Dismiss notification"
          @click="dismissToast(toast.id)"
        >
          <AppIcon name="close" :size="12" />
        </button>
      </div>
    </transition-group>
  </div>
</template>

<style scoped>
.toast-container {
  position: fixed;
  top: 48px;
  right: 20px;
  z-index: 9999;
  display: flex;
  flex-direction: column;
  pointer-events: none;
  max-width: 420px;
  width: calc(100vw - 40px);
}

.toast-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.toast-card {
  pointer-events: auto;
  display: flex;
  align-items: flex-start;
  gap: var(--om-space-5);
  padding: var(--om-space-6) var(--om-space-7);
  border-radius: var(--om-radius-md);
  background: var(--om-bg-raised);
  border: 1px solid var(--om-line-rule);
  box-shadow: 0 12px 32px var(--om-shadow);
  transition: transform var(--om-dur-base) var(--om-ease-enter),
    opacity var(--om-dur-base) var(--om-ease-enter);
}

.toast-error {
  border-left: 2px solid var(--om-status-danger);
}

.toast-warning {
  border-left: 2px solid var(--om-signal-value);
}

.toast-success {
  border-left: 2px solid var(--om-status-success);
}

.toast-info {
  border-left: 2px solid var(--om-signal-action);
}

.toast-icon {
  display: flex;
  align-items: center;
  flex-shrink: 0;
  padding-top: 1px;
}

.toast-error .toast-icon { color: var(--om-status-danger); }
.toast-warning .toast-icon { color: var(--om-signal-value); }
.toast-success .toast-icon { color: var(--om-status-success); }
.toast-info .toast-icon { color: var(--om-signal-action); }

.toast-body {
  flex: 1;
  min-width: 0;
}

.toast-title {
  margin: 0 0 2px 0;
  font-size: 0.85rem;
  font-weight: 600;
  color: var(--color-text-primary);
}

.toast-message {
  margin: 0;
  font-size: 0.78rem;
  line-height: 1.35;
  color: var(--color-text-secondary);
  word-break: break-word;
}

.toast-dismiss-btn {
  background: transparent;
  border: none;
  cursor: pointer;
  color: var(--color-text-muted);
  font-size: 0.75rem;
  padding: 2px 4px;
  border-radius: var(--om-radius-sm);
  line-height: 1;
  flex-shrink: 0;
  transition: color 0.15s ease, background 0.15s ease;
}

.toast-dismiss-btn:hover {
  color: var(--color-text-primary);
  background: var(--color-bg-hover);
}

.toast-fade-enter-active,
.toast-fade-leave-active {
  transition: transform var(--om-dur-base) var(--om-ease-enter), opacity var(--om-dur-base) var(--om-ease-enter);
}

.toast-fade-enter-from {
  opacity: 0;
  transform: translateX(30px);
}

.toast-fade-leave-to {
  opacity: 0;
  transform: translateY(-10px);
}
</style>
