<template>
  <div class="modal-overlay" @click.self="close">
    <div class="modal">
      <div class="modal-header">
        <span>{{ isEdit ? '编辑连接' : '新建连接' }}</span>
        <button class="icon-close" @click="close">×</button>
      </div>
      <div class="modal-body">
        <div class="form-group">
          <label>连接名称</label>
          <input type="text" v-model="form.name" placeholder="请输入连接名称" />
        </div>
        <div class="form-row">
          <div class="form-group">
            <label>连接地址</label>
            <input type="text" v-model="form.host" placeholder="IP或域名" />
          </div>
          <div class="form-group" style="max-width: 120px;">
            <label>端口</label>
            <input type="number" v-model.number="form.port" min="1" max="65535" />
          </div>
        </div>
        <div class="form-group">
          <label>用户名</label>
          <input type="text" v-model="form.username" placeholder="SSH用户名" />
        </div>
        <div class="form-group">
          <label>密码</label>
          <input type="password" v-model="form.password" placeholder="SSH密码" />
        </div>
        <div class="form-row">
          <div class="form-group">
            <label>连接超时时间（秒）</label>
            <input type="number" v-model.number="form.timeout" min="5" max="300" />
          </div>
          <div class="form-group">
            <label>分组</label>
            <div class="group-select-row">
              <select v-model="form.groupId">
                <option v-for="g in store.groups" :key="g.id" :value="g.id">{{ g.name }}</option>
              </select>
              <button class="btn group-add-btn" title="新建分组" @click="openNewGroup">+</button>
            </div>
          </div>
        </div>
      </div>
      <div class="modal-footer">
        <button class="btn" @click="close">取消</button>
        <button class="btn btn-primary" @click="save">{{ isEdit ? '保存' : '创建' }}</button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { reactive, ref, onMounted, onUnmounted, computed } from 'vue'
import { useStore } from '../store'
import { useToast } from '../composables/useToast'

const emit = defineEmits<{ close: [] }>()
const props = defineProps<{ editConn?: Connection | null }>()
const store = useStore()
const { showToast } = useToast()

const editingId = ref<number | null>(null)
const isEdit = computed(() => editingId.value !== null)

const form = reactive({
  name: '',
  host: '',
  port: 22,
  username: '',
  password: '',
  timeout: 30,
  groupId: 1 as number | null,
})

function close() { emit('close') }

function openNewGroup() {
  window.dispatchEvent(new CustomEvent('open-new-group'))
}

function loadConnection(conn: Connection) {
  editingId.value = conn.id
  form.name = conn.name
  form.host = conn.host
  form.port = conn.port
  form.username = conn.username
  form.password = conn.password
  form.timeout = conn.timeout
  form.groupId = conn.group_id
}

async function save() {
  if (!form.name.trim()) { showToast('请输入连接名称', 'error'); return }
  if (!form.host.trim()) { showToast('请输入连接地址', 'error'); return }
  if (!form.username.trim()) { showToast('请输入用户名', 'error'); return }
  if (!form.password) { showToast('请输入密码', 'error'); return }

  const payload = {
    name: form.name.trim(),
    host: form.host.trim(),
    port: form.port,
    username: form.username.trim(),
    password: form.password,
    timeout: form.timeout,
    group_id: form.groupId,
  }

  if (isEdit.value && editingId.value !== null) {
    const ok = await store.updateConnection(editingId.value, payload)
    if (ok) { showToast('连接已更新', 'success'); close() }
    else { showToast('更新连接失败', 'error') }
  } else {
    const ok = await store.createConnection(payload)
    if (ok) { showToast('连接已创建', 'success'); close() }
    else { showToast('创建连接失败', 'error') }
  }
}

function handleEsc() { close() }
onMounted(() => {
  if (props.editConn) {
    loadConnection(props.editConn)
  } else {
    form.groupId = store.groups[0]?.id ?? null
  }
  window.addEventListener('close-modal', handleEsc)
})
onUnmounted(() => {
  window.removeEventListener('close-modal', handleEsc)
})
</script>

<style scoped>
.group-select-row { display: flex; gap: 8px; }
.group-select-row select { flex: 1; }
.group-add-btn {
  padding: 0 12px; font-size: 18px; line-height: 1;
  flex-shrink: 0;
}
.icon-close {
  background: none; border: none; font-size: 20px;
  color: var(--text-muted); cursor: pointer; padding: 0 4px;
}
.icon-close:hover { color: var(--danger-color); }
</style>
