<template>
  <Transition name="toast">
    <div v-if="toastMessage" class="toast" :class="toastType">
      {{ toastMessage }}
    </div>
  </Transition>
</template>

<script setup lang="ts">
import { useToast } from '../composables/useToast'
const { toastMessage, toastType } = useToast()
</script>
