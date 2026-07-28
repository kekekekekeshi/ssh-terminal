<template>
  <div class="modal-overlay" @click.self="close">
    <div class="modal" style="min-width: 360px;">
      <div class="modal-header">
        <span>新建分组</span>
        <button class="icon-close" @click="close">×</button>
      </div>
      <div class="modal-body">
        <div class="form-group">
          <label>分组名称</label>
          <input type="text" v-model="form.name" placeholder="请输入分组名称" />
        </div>
        <div class="form-group">
          <label>分组描述</label>
          <textarea v-model="form.description" placeholder="可选" rows="3" style="resize: vertical;"></textarea>
        </div>
      </div>
      <div class="modal-footer">
        <button class="btn" @click="close">取消</button>
        <button class="btn btn-primary" @click="save">保存</button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { reactive, onMounted, onUnmounted } from 'vue'
import { useStore } from '../store'
import { useToast } from '../composables/useToast'

const emit = defineEmits<{ close: [] }>()
const store = useStore()
const { showToast } = useToast()

const form = reactive({ name: '', description: '' })

function close() { emit('close') }

async function save() {
  if (!form.name.trim()) { showToast('请输入分组名称', 'error'); return }
  const ok = await store.createGroup({ name: form.name.trim(), description: form.description.trim() })
  if (ok) { showToast('分组已创建', 'success'); close() }
  else { showToast('创建分组失败', 'error') }
}

function handleEsc() { close() }
onMounted(() => window.addEventListener('close-modal', handleEsc))
onUnmounted(() => window.removeEventListener('close-modal', handleEsc))
</script>

<style scoped>
.icon-close {
  background: none; border: none; font-size: 20px;
  color: var(--text-muted); cursor: pointer; padding: 0 4px;
}
.icon-close:hover { color: var(--danger-color); }
</style>
