<template>
  <div class="modal-overlay" @click.self="close">
    <div class="modal">
      <div class="modal-header">
        <span>设置</span>
        <button class="icon-close" @click="close">×</button>
      </div>
      <div class="modal-body">
        <div class="form-group">
          <label>主题</label>
          <select v-model="form.theme">
            <option value="light">Light（浅色）</option>
            <option value="dark">Dark（深色）</option>
            <option value="dracula">Dracula</option>
            <option value="solarized-dark">Solarized Dark</option>
            <option value="nord">Nord</option>
          </select>
        </div>
        <div class="form-group">
          <label>字体</label>
          <select v-model="form.fontFamily">
            <option value="仿宋_GB2312">仿宋_GB2312</option>
            <option value="宋体">宋体</option>
            <option value="微软雅黑">微软雅黑</option>
            <option value="Consolas">Consolas</option>
            <option value="Courier New">Courier New</option>
            <option value="Monaco">Monaco</option>
            <option value="Menlo">Menlo</option>
          </select>
        </div>
        <div class="form-group">
          <label>字号</label>
          <input type="number" v-model.number="form.fontSize" min="8" max="32" />
        </div>
        <div class="form-group">
          <label>连接超时时间（秒）</label>
          <input type="number" v-model.number="form.connectionTimeout" min="5" max="300" />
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

const form = reactive<AppSettings>({ ...store.settings })

function close() { emit('close') }

async function save() {
  if (!form.fontSize || form.fontSize < 8 || form.fontSize > 32) {
    showToast('字号范围 8-32', 'error'); return
  }
  if (!form.connectionTimeout || form.connectionTimeout < 5) {
    showToast('超时时间不能少于5秒', 'error'); return
  }
  const ok = await store.saveSettings({ ...form })
  if (ok) { showToast('设置已保存', 'success'); close() }
  else { showToast('保存设置失败', 'error') }
}

function handleEsc() { close() }
onMounted(() => window.addEventListener('close-modal', handleEsc))
onUnmounted(() => window.removeEventListener('close-modal', handleEsc))
</script>
