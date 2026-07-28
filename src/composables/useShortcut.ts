import { exit } from '@tauri-apps/plugin-process'

let quitPressed = false
let quitTimer: ReturnType<typeof setTimeout> | null = null

export function useShortcut() {
  window.addEventListener('keydown', handleKeydown)
}

async function handleKeydown(e: KeyboardEvent) {
  // Ctrl+W / Ctrl+Shift+W 关闭当前标签
  if ((e.ctrlKey || e.metaKey) && (e.key === 'w' || e.key === 'W')) {
    e.preventDefault()
    window.dispatchEvent(new CustomEvent('close-current-tab'))
    return
  }

  // Ctrl+Q 双击退出
  if ((e.ctrlKey || e.metaKey) && (e.key === 'q' || e.key === 'Q')) {
    e.preventDefault()
    if (quitPressed) {
      await exit(0)
    } else {
      quitPressed = true
      window.dispatchEvent(new CustomEvent('show-quit-hint'))
      if (quitTimer) clearTimeout(quitTimer)
      quitTimer = setTimeout(() => {
        quitPressed = false
      }, 1500)
    }
  }

  // ESC 关闭弹窗
  if (e.key === 'Escape') {
    window.dispatchEvent(new CustomEvent('close-modal'))
  }
}
