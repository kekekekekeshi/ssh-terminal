import { defineStore } from 'pinia'
import { ref, computed } from 'vue'
import * as api from '../lib/api'

export const useStore = defineStore('app', () => {
  const settings = ref<AppSettings>({
    theme: 'light',
    fontFamily: '仿宋_GB2312',
    fontSize: 14,
    connectionTimeout: 30,
  })

  const groups = ref<Group[]>([])
  const connections = ref<Connection[]>([])
  const tabs = ref<TabSession[]>([])
  const activeTabId = ref<string | null>(null)

  const groupedConnections = computed(() => {
    const map = new Map<number, Connection[]>()
    for (const conn of connections.value) {
      const gid = conn.group_id || 0
      if (!map.has(gid)) map.set(gid, [])
      map.get(gid)!.push(conn)
    }
    return map
  })

  const activeTab = computed(() => tabs.value.find((t) => t.id === activeTabId.value) || null)

  async function loadSettings() {
    try { settings.value = await api.settingsGet() } catch (e) { console.error(e) }
  }

  async function saveSettings(s: AppSettings) {
    try { settings.value = await api.settingsSave(s); return true } catch (e) { return false }
  }

  async function loadGroups() {
    try { groups.value = await api.groupList() } catch (e) { console.error(e) }
  }

  async function createGroup(g: { name: string; description?: string }) {
    try { await api.groupCreate(g); await loadGroups(); return true } catch (e) { return false }
  }

  async function deleteGroup(id: number) {
    try { await api.groupDelete(id); await loadGroups(); await loadConnections(); return true } catch (e) { return false }
  }

  async function loadConnections() {
    try { connections.value = await api.connectionList() } catch (e) { console.error(e) }
  }

  async function createConnection(c: Omit<Connection, 'id' | 'created_at'>) {
    try { await api.connectionCreate(c); await loadConnections(); return true } catch (e) { return false }
  }

  async function updateConnection(id: number, c: Partial<Connection>) {
    try { await api.connectionUpdate(id, c); await loadConnections(); return true } catch (e) { return false }
  }

  async function deleteConnection(id: number) {
    try { await api.connectionDelete(id); await loadConnections(); return true } catch (e) { return false }
  }

  async function openTab(connectionId: number) {
    const conn = connections.value.find((c) => c.id === connectionId)
    if (!conn) return
    const existing = tabs.value.find((t) => t.connectionId === connectionId && t.status !== 'disconnected')
    if (existing) { activeTabId.value = existing.id; return }

    const tabId = `tab-${Date.now()}-${Math.random().toString(36).slice(2, 8)}`
    tabs.value.push({ id: tabId, connectionId, title: conn.name, status: 'connecting' })
    activeTabId.value = tabId

    try {
      const sessionId = await api.sshConnect(connectionId)
      const t = tabs.value.find((t) => t.id === tabId)
      if (t) {
        t.sessionId = sessionId
        t.status = 'connected'
      }
    } catch (e) {
      const t = tabs.value.find((t) => t.id === tabId)
      if (t) t.status = 'error'
      throw e
    }
  }

  function closeTab(tabId: string) {
    const tab = tabs.value.find((t) => t.id === tabId)
    if (tab && tab.status === 'connected' && tab.sessionId) api.sshDisconnect(tab.sessionId)
    const idx = tabs.value.findIndex((t) => t.id === tabId)
    if (idx >= 0) tabs.value.splice(idx, 1)
    if (activeTabId.value === tabId) {
      activeTabId.value = tabs.value.length > 0 ? tabs.value[tabs.value.length - 1].id : null
    }
  }

  function setActiveTab(tabId: string) { activeTabId.value = tabId }

  function updateTabStatus(tabId: string, status: TabSession['status']) {
    const t = tabs.value.find((t) => t.id === tabId)
    if (t) t.status = status
  }

  return {
    settings, groups, connections, tabs, activeTabId,
    groupedConnections, activeTab,
    loadSettings, saveSettings,
    loadGroups, createGroup, deleteGroup,
    loadConnections, createConnection, updateConnection, deleteConnection,
    openTab, closeTab, setActiveTab, updateTabStatus,
  }
})
