import { ref } from 'vue'

const toastMessage = ref('')
const toastType = ref<'error' | 'success'>('error')
let toastTimer: ReturnType<typeof setTimeout> | null = null

export function useToast() {
  function showToast(message: string, type: 'error' | 'success' = 'error', duration = 2000) {
    toastMessage.value = message
    toastType.value = type
    if (toastTimer) clearTimeout(toastTimer)
    toastTimer = setTimeout(() => {
      toastMessage.value = ''
    }, duration)
  }

  return { toastMessage, toastType, showToast }
}
