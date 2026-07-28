<template>
  <div ref="terminalContainer" class="terminal-container"></div>
</template>

<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch } from 'vue'
import { Terminal } from '@xterm/xterm'
import { FitAddon } from '@xterm/addon-fit'
import { WebLinksAddon } from '@xterm/addon-web-links'
import { useStore } from '../store'
import { sshSendData, sshResize } from '../lib/api'
import '@xterm/xterm/css/xterm.css'

const props = defineProps<{ tab: TabSession; settings: AppSettings }>()
const store = useStore()
const terminalContainer = ref<HTMLElement | null>(null)

let terminal: Terminal | null = null
let fitAddon: FitAddon | null = null
let resizeObserver: ResizeObserver | null = null
let dataListener: ((e: Event) => void) | null = null
let closeListener: ((e: Event) => void) | null = null

const themeMap: Record<string, any> = {
  light: {
    background: '#ffffff', foreground: '#333333', cursor: '#333333',
    black: '#000000', red: '#e74c3c', green: '#27ae60', yellow: '#f39c12',
    blue: '#2980b9', magenta: '#8e44ad', cyan: '#16a085', white: '#bdc3c7',
    brightBlack: '#7f8c8d', brightRed: '#e74c3c', brightGreen: '#2ecc71',
    brightYellow: '#f1c40f', brightBlue: '#3498db', brightMagenta: '#9b59b6',
    brightCyan: '#1abc9c', brightWhite: '#ecf0f1',
  },
  dark: {
    background: '#1a1a2e', foreground: '#e0e0e0', cursor: '#e0e0e0',
    black: '#000000', red: '#ff5e5e', green: '#00ff88', yellow: '#ffcc00',
    blue: '#0fbcf9', magenta: '#ff00ff', cyan: '#00ffff', white: '#ffffff',
    brightBlack: '#808080', brightRed: '#ff8a8a', brightGreen: '#00ffaa',
    brightYellow: '#ffe066', brightBlue: '#00d8ff', brightMagenta: '#ff66ff',
    brightCyan: '#7fffd4', brightWhite: '#ffffff',
  },
  dracula: {
    background: '#282a36', foreground: '#f8f8f2', cursor: '#f8f8f2',
    black: '#000000', red: '#ff5555', green: '#50fa7b', yellow: '#f1fa8c',
    blue: '#bd93f9', magenta: '#ff79c6', cyan: '#8be9fd', white: '#bfbfbf',
    brightBlack: '#4d4d4d', brightRed: '#ff6e67', brightGreen: '#5af78e',
    brightYellow: '#f4f99d', brightBlue: '#caa9fa', brightMagenta: '#ff92d0',
    brightCyan: '#9aedfe', brightWhite: '#e6e6e6',
  },
  'solarized-dark': {
    background: '#002b36', foreground: '#93a1a1', cursor: '#93a1a1',
    black: '#073642', red: '#dc322f', green: '#859900', yellow: '#b58900',
    blue: '#268bd2', magenta: '#d33682', cyan: '#2aa198', white: '#eee8d5',
    brightBlack: '#002b36', brightRed: '#cb4b16', brightGreen: '#586e75',
    brightYellow: '#657b83', brightBlue: '#839496', brightMagenta: '#6c71c4',
    brightCyan: '#93a1a1', brightWhite: '#fdf6e3',
  },
  nord: {
    background: '#2e3440', foreground: '#d8dee9', cursor: '#d8dee9',
    black: '#3b4252', red: '#bf616a', green: '#a3be8c', yellow: '#ebcb8b',
    blue: '#81a1c1', magenta: '#b48ead', cyan: '#88c0d0', white: '#e5e9f0',
    brightBlack: '#4c566a', brightRed: '#bf616a', brightGreen: '#a3be8c',
    brightYellow: '#ebcb8b', brightBlue: '#81a1c1', brightMagenta: '#b48ead',
    brightCyan: '#8fbcbb', brightWhite: '#eceff4',
  },
}

onMounted(() => { initTerminal() })
onUnmounted(() => { destroyTerminal() })
watch(() => props.settings, () => { applySettings() }, { deep: true })

function initTerminal() {
  if (!terminalContainer.value) return

  terminal = new Terminal({
    fontSize: props.settings.fontSize,
    fontFamily: props.settings.fontFamily + ', monospace',
    theme: themeMap[props.settings.theme] || themeMap.light,
    cursorBlink: true,
    allowProposedApi: true,
    scrollback: 10000,
  })

  fitAddon = new FitAddon()
  terminal.loadAddon(fitAddon)
  terminal.loadAddon(new WebLinksAddon())
  terminal.open(terminalContainer.value)
  fitAddon.fit()

  terminal.onData((data) => {
    if (props.tab.status === 'connected' && props.tab.sessionId) {
      sshSendData(props.tab.sessionId, data)
    }
  })

  dataListener = (e: Event) => {
    const detail = (e as CustomEvent).detail
    if (detail.sessionId === props.tab.sessionId && terminal) {
      terminal.write(detail.data)
    }
  }
  window.addEventListener('ssh-data', dataListener)

  closeListener = (e: Event) => {
    const detail = (e as CustomEvent).detail
    if (detail.sessionId === props.tab.sessionId && terminal) {
      terminal.write('\r\n\x1b[31m[连接已断开]\x1b[0m\r\n')
    }
  }
  window.addEventListener('ssh-close', closeListener)

  resizeObserver = new ResizeObserver(() => {
    if (fitAddon && terminal) {
      fitAddon.fit()
      if (props.tab.status === 'connected' && props.tab.sessionId) {
        sshResize(props.tab.sessionId, terminal.cols, terminal.rows)
      }
    }
  })
  resizeObserver.observe(terminalContainer.value)
}

function applySettings() {
  if (!terminal) return
  terminal.options.fontSize = props.settings.fontSize
  terminal.options.fontFamily = props.settings.fontFamily + ', monospace'
  terminal.options.theme = themeMap[props.settings.theme] || themeMap.light
  if (fitAddon) fitAddon.fit()
}

function destroyTerminal() {
  if (dataListener) window.removeEventListener('ssh-data', dataListener)
  if (closeListener) window.removeEventListener('ssh-close', closeListener)
  if (resizeObserver) resizeObserver.disconnect()
  if (terminal) terminal.dispose()
  terminal = null
  fitAddon = null
}
</script>

<style scoped>
.terminal-container {
  width: 100%;
  height: 100%;
  padding: 4px;
  overflow: hidden;
}
.terminal-container :deep(.xterm) {
  height: 100%;
}
</style>
