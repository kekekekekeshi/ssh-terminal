<template>
  <div class="app-container" :data-theme="store.settings.theme">
    <div class="main-layout">
      <Sidebar />
      <TerminalArea />
    </div>
    <SettingsModal v-if="showSettings" @close="showSettings = false" />
    <NewConnectionModal v-if="showNewConn" :edit-conn="editingConn" @close="showNewConn = false" />
    <NewGroupModal v-if="showNewGroup" @close="showNewGroup = false" />
    <Toast />
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import { useStore } from './store'
import Sidebar from './components/Sidebar.vue'
import TerminalArea from './components/TerminalArea.vue'
import SettingsModal from './components/SettingsModal.vue'
import NewConnectionModal from './components/NewConnectionModal.vue'
import NewGroupModal from './components/NewGroupModal.vue'
import Toast from './components/Toast.vue'
import { useToast } from './composables/useToast'
import { useShortcut } from './composables/useShortcut'
import { onSshData, onSshClose, onSshError } from './lib/api'
import type { UnlistenFn } from '@tauri-apps/api/event'

const store = useStore()
const showSettings = ref(false)
const showNewConn = ref(false)
const showNewGroup = ref(false)
const editingConn = ref<Connection | null>(null)

const { showToast } = useToast()

// 暴露给子组件控制弹窗
window.addEventListener('open-settings', () => (showSettings.value = true))
window.addEventListener('open-new-connection', () => {
  editingConn.value = null
  showNewConn.value = true
})
window.addEventListener('edit-connection', (e) => {
  editingConn.value = (e as CustomEvent).detail as Connection
  showNewConn.value = true
})
window.addEventListener('open-new-group', () => (showNewGroup.value = true))

// SSH 事件监听
let unlistenData: UnlistenFn | null = null
let unlistenClose: UnlistenFn | null = null
let unlistenError: UnlistenFn | null = null

onMounted(async () => {
  await Promise.all([store.loadSettings(), store.loadGroups(), store.loadConnections()])

  unlistenData = await onSshData(({ sessionId, data }) => {
    window.dispatchEvent(new CustomEvent('ssh-data', { detail: { sessionId, data } }))
  })
  unlistenClose = await onSshClose(({ sessionId }) => {
    const tab = store.tabs.find((t) => t.sessionId === sessionId)
    if (tab) store.updateTabStatus(tab.id, 'disconnected')
    window.dispatchEvent(new CustomEvent('ssh-close', { detail: { sessionId } }))
  })
  unlistenError = await onSshError(({ sessionId, error, data }) => {
    const tab = store.tabs.find((t) => t.sessionId === sessionId)
    if (tab) store.updateTabStatus(tab.id, 'error')
    showToast(error || data || 'SSH连接错误', 'error')
  })

  useShortcut()
})

onUnmounted(() => {
  unlistenData?.()
  unlistenClose?.()
  unlistenError?.()
})
</script>

<style scoped>
.app-container {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
}

.main-layout {
  flex: 1;
  display: flex;
  overflow: hidden;
}
</style>
