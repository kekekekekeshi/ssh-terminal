<template>
  <div class="terminal-area">
    <div class="tab-bar" v-if="store.tabs.length > 0">
      <div
        v-for="tab in store.tabs"
        :key="tab.id"
        class="tab-item"
        :class="{ active: tab.id === store.activeTabId, dragging: dragId === tab.id }"
        :draggable="true"
        @click="store.setActiveTab(tab.id)"
        @dragstart="onDragStart($event, tab.id)"
        @dragover.prevent="onDragOver($event, tab.id)"
        @dragend="onDragEnd"
        @drop.prevent
      >
        <span class="tab-status" :class="tab.status"></span>
        <span class="tab-title">{{ tab.title }}</span>
        <button class="tab-close" @click.stop="closeTab(tab.id)">×</button>
      </div>
    </div>

    <div class="terminal-content" v-if="store.activeTab">
      <TerminalView :key="store.activeTab.id" :tab="store.activeTab" :settings="store.settings" />
    </div>

    <div class="empty-state" v-else>
      <div class="empty-icon">
        <svg width="64" height="64" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
          <polyline points="4 17 10 11 4 5"/>
          <line x1="12" y1="19" x2="20" y2="19"/>
        </svg>
      </div>
      <p class="empty-text">暂无连接，请从左侧选择或新建连接</p>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import { useStore } from '../store'
import TerminalView from './TerminalView.vue'

const store = useStore()
const dragId = ref<string | null>(null)
const dragOverId = ref<string | null>(null)

function closeTab(tabId: string) {
  store.closeTab(tabId)
}

function onDragStart(e: DragEvent, tabId: string) {
  dragId.value = tabId
  e.dataTransfer?.setData('text/plain', tabId)
}

function onDragOver(e: DragEvent, tabId: string) {
  if (dragId.value && dragId.value !== tabId) {
    dragOverId.value = tabId
    const fromIdx = store.tabs.findIndex((t) => t.id === dragId.value)
    const toIdx = store.tabs.findIndex((t) => t.id === tabId)
    if (fromIdx >= 0 && toIdx >= 0) {
      const tabs = [...store.tabs]
      const [moved] = tabs.splice(fromIdx, 1)
      tabs.splice(toIdx, 0, moved)
      store.tabs.splice(0, store.tabs.length, ...tabs)
    }
  }
}

function onDragEnd() {
  dragId.value = null
  dragOverId.value = null
}

function handleCloseCurrentTab() {
  if (store.activeTabId) store.closeTab(store.activeTabId)
}

onMounted(() => window.addEventListener('close-current-tab', handleCloseCurrentTab))
onUnmounted(() => window.removeEventListener('close-current-tab', handleCloseCurrentTab))
</script>

<style scoped>
.terminal-area {
  flex: 1; display: flex; flex-direction: column;
  overflow: hidden; background: var(--bg-primary);
}
.tab-bar {
  display: flex; background: var(--bg-secondary);
  border-bottom: 1px solid var(--border-color);
  padding: 0 4px; min-height: 36px; overflow-x: auto;
}
.tab-item {
  display: flex; align-items: center; gap: 6px;
  padding: 6px 12px; margin: 4px 2px; border-radius: 4px;
  cursor: pointer; font-size: 13px; color: var(--text-secondary);
  background: transparent; border: 1px solid transparent;
  white-space: nowrap; user-select: none;
}
.tab-item:hover { background: var(--bg-tertiary); }
.tab-item.active {
  background: var(--bg-tertiary); color: var(--text-primary);
  border-color: var(--border-color);
}
.tab-item.dragging { opacity: 0.5; }
.tab-status { width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0; }
.tab-status.connecting { background: var(--warning-color); }
.tab-status.connected { background: var(--success-color); }
.tab-status.disconnected { background: var(--text-muted); }
.tab-status.error { background: var(--danger-color); }
.tab-title { max-width: 120px; overflow: hidden; text-overflow: ellipsis; }
.tab-close {
  background: none; border: none; color: var(--text-muted);
  font-size: 16px; padding: 0 2px; line-height: 1; display: flex; align-items: center;
}
.tab-close:hover { color: var(--danger-color); }
.terminal-content { flex: 1; overflow: hidden; position: relative; }
.empty-state {
  flex: 1; display: flex; flex-direction: column;
  align-items: center; justify-content: center; color: var(--text-muted);
}
.empty-icon { margin-bottom: 16px; opacity: 0.4; }
.empty-text { font-size: 14px; }
</style>
