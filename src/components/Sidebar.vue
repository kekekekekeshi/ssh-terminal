<template>
  <div class="sidebar">
    <div class="sidebar-header">
      <button class="icon-btn" title="设置" @click="openSettings">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <circle cx="12" cy="12" r="3"/>
          <path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/>
        </svg>
      </button>
      <span class="sidebar-title">SSH 连接</span>
      <button class="icon-btn" title="新建连接" @click="openNewConn">
        <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
          <line x1="12" y1="5" x2="12" y2="19"/>
          <line x1="5" y1="12" x2="19" y2="12"/>
        </svg>
      </button>
    </div>

    <div class="connection-list">
      <template v-for="group in store.groups" :key="group.id">
        <div class="group-item" @click="toggleGroup(group.id)">
          <svg class="chevron" :class="{ expanded: expandedGroups.has(group.id) }"
            width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
            <polyline points="9 18 15 12 9 6"/>
          </svg>
          <span class="group-name">{{ group.name }}</span>
          <span class="group-count">{{ getGroupConns(group.id).length }}</span>
          <button class="group-del-btn" title="删除分组" @click.stop="handleDeleteGroup(group)">
            <svg width="13" height="13" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
              <polyline points="3 6 5 6 21 6"/>
              <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>
            </svg>
          </button>
        </div>
        <div v-show="expandedGroups.has(group.id)" class="group-connections">
          <div v-for="conn in getGroupConns(group.id)" :key="conn.id" class="connection-item">
            <div class="conn-info" @click="handleConnect(conn)">
              <div class="conn-name">{{ conn.name }}</div>
              <div class="conn-detail">{{ conn.host }}:{{ conn.port }}</div>
            </div>
            <div class="conn-actions">
              <button class="conn-btn" :class="{ connected: isConnActive(conn.id) }" @click.stop="handleConnect(conn)">
                {{ isConnActive(conn.id) ? '已连接' : '连接' }}
              </button>
              <button class="conn-icon-btn" title="编辑" @click.stop="handleEdit(conn)">
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <path d="M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7"/>
                  <path d="M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z"/>
                </svg>
              </button>
              <button class="conn-icon-btn danger" title="删除" @click.stop="handleDelete(conn)">
                <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                  <polyline points="3 6 5 6 21 6"/>
                  <path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/>
                </svg>
              </button>
            </div>
          </div>
        </div>
      </template>
    </div>

    <div v-if="deleteTarget" class="modal-overlay" @click.self="deleteTarget = null">
      <div class="confirm-modal">
        <div class="confirm-title">确认删除</div>
        <div v-if="!('host' in deleteTarget)" class="confirm-msg">
          确定删除分组「{{ deleteTarget.name }}」吗？分组内的所有连接将一并删除，此操作不可撤销。
        </div>
        <div v-else class="confirm-msg">确定删除连接「{{ deleteTarget.name }}」吗？此操作不可撤销。</div>
        <div class="confirm-actions">
          <button class="btn" @click="deleteTarget = null">取消</button>
          <button class="btn btn-danger" @click="confirmDelete">删除</button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useStore } from '../store'
import { useToast } from '../composables/useToast'

const store = useStore()
const { showToast } = useToast()
const expandedGroups = ref(new Set<number>())
const deleteTarget = ref<Connection | Group | null>(null)

function openSettings() { window.dispatchEvent(new CustomEvent('open-settings')) }
function openNewConn() { window.dispatchEvent(new CustomEvent('open-new-connection')) }

onMounted(() => {
  store.groups.forEach((g) => expandedGroups.value.add(g.id))
})

function toggleGroup(id: number) {
  if (expandedGroups.value.has(id)) expandedGroups.value.delete(id)
  else expandedGroups.value.add(id)
}

function getGroupConns(groupId: number) {
  return store.connections.filter((c) => c.group_id === groupId)
}

function isConnActive(connId: number) {
  return store.tabs.some((t) => t.connectionId === connId && t.status === 'connected')
}

async function handleConnect(conn: Connection) {
  try {
    await store.openTab(conn.id)
  } catch (e: any) {
    showToast(`连接失败: ${e.message || '未知错误'}`, 'error')
  }
}

function handleEdit(conn: Connection) {
  window.dispatchEvent(new CustomEvent('edit-connection', { detail: conn }))
}

async function handleDelete(conn: Connection) {
  deleteTarget.value = conn
}

function handleDeleteGroup(group: Group) {
  deleteTarget.value = group
}

async function confirmDelete() {
  if (!deleteTarget.value) return
  const target = deleteTarget.value
  deleteTarget.value = null
  if (!('host' in target)) {
    const ok = await store.deleteGroup(target.id)
    if (ok) showToast('分组已删除', 'success')
    else showToast('删除分组失败', 'error')
  } else {
    const ok = await store.deleteConnection(target.id)
    if (ok) showToast('连接已删除', 'success')
    else showToast('删除连接失败', 'error')
  }
}
</script>

<style scoped>
.sidebar {
  width: 280px;
  min-width: 280px;
  background: var(--bg-secondary);
  border-right: 1px solid var(--border-color);
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.sidebar-header {
  padding: 10px 12px;
  display: flex;
  align-items: center;
  gap: 8px;
  border-bottom: 1px solid var(--border-color);
}
.sidebar-title {
  flex: 1;
  font-size: 14px;
  font-weight: 600;
  color: var(--text-primary);
}
.icon-btn {
  background: transparent;
  border: none;
  color: var(--text-secondary);
  padding: 6px;
  border-radius: 4px;
  display: flex;
  align-items: center;
  justify-content: center;
}
.icon-btn:hover { background: var(--bg-tertiary); color: var(--accent-color); }
.connection-list { flex: 1; overflow-y: auto; padding: 4px 0; }
.group-item {
  display: flex; align-items: center; padding: 8px 12px;
  cursor: pointer; gap: 6px; user-select: none;
}
.group-item:hover { background: var(--bg-tertiary); }
.group-del-btn {
  background: transparent; border: none; color: var(--text-muted);
  padding: 2px; border-radius: 4px; display: flex; align-items: center;
  justify-content: center; cursor: pointer; opacity: 0; transition: opacity 0.2s;
}
.group-item:hover .group-del-btn { opacity: 1; }
.group-del-btn:hover { background: var(--bg-primary); color: var(--danger-color); }
.chevron { transition: transform 0.2s; color: var(--text-muted); flex-shrink: 0; }
.chevron.expanded { transform: rotate(90deg); }
.group-name { flex: 1; font-size: 13px; font-weight: 600; color: var(--text-primary); }
.group-count {
  font-size: 11px; color: var(--text-muted);
  background: var(--bg-tertiary); padding: 1px 6px; border-radius: 10px;
}
.group-connections { padding-left: 20px; }
.connection-item {
  display: flex; align-items: center; padding: 8px 12px; gap: 8px;
}
.connection-item:hover { background: var(--bg-tertiary); }
.conn-info { flex: 1; min-width: 0; }
.conn-name {
  font-size: 13px; color: var(--text-primary);
  white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
}
.conn-detail { font-size: 11px; color: var(--text-muted); margin-top: 2px; }
.conn-btn {
  padding: 4px 10px; font-size: 12px; border-radius: 4px;
  background: var(--accent-color); color: #fff; border: none; flex-shrink: 0;
}
.conn-btn:hover { background: var(--accent-hover); }
.conn-btn.connected { background: var(--success-color); }
.conn-actions { display: flex; align-items: center; gap: 4px; flex-shrink: 0; }
.conn-icon-btn {
  background: transparent; border: none; color: var(--text-muted);
  padding: 4px; border-radius: 4px; display: flex; align-items: center;
  justify-content: center; cursor: pointer;
}
.conn-icon-btn:hover { background: var(--bg-tertiary); color: var(--accent-color); }
.conn-icon-btn.danger:hover { color: var(--danger-color); }
.conn-info { cursor: pointer; }
.conn-info:hover .conn-name { color: var(--accent-color); }
.modal-overlay {
  position: fixed; top: 0; left: 0; right: 0; bottom: 0;
  background: rgba(0,0,0,0.4); display: flex; align-items: center;
  justify-content: center; z-index: 1000;
}
.confirm-modal {
  background: var(--bg-primary); border-radius: 8px; padding: 20px;
  min-width: 320px; max-width: 400px; box-shadow: 0 8px 32px rgba(0,0,0,0.3);
}
.confirm-title { font-size: 16px; font-weight: 600; color: var(--text-primary); margin-bottom: 8px; }
.confirm-msg { font-size: 13px; color: var(--text-secondary); margin-bottom: 16px; line-height: 1.5; }
.confirm-actions { display: flex; justify-content: flex-end; gap: 8px; }
.btn {
  padding: 6px 16px; font-size: 13px; border-radius: 4px;
  border: 1px solid var(--border-color); background: var(--bg-secondary);
  color: var(--text-primary); cursor: pointer;
}
.btn:hover { background: var(--bg-tertiary); }
.btn-danger { background: #e53e3e; color: #fff; border-color: #e53e3e; }
.btn-danger:hover { background: #c53030; }
</style>
