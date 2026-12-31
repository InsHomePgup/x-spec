<script setup lang="ts">
import { XSpecWorkspace } from '@x-spec/ui'
import { onMounted, ref } from 'vue'
import { TauriHardwareProvider } from './providers/tauriProvider'

const provider = new TauriHardwareProvider()
const runtimeLabel = ref('正在检查运行权限…')

onMounted(async () => {
  try {
    const info = await provider.getRuntimeInfo()
    runtimeLabel.value = info.isElevated
      ? `管理员权限 · 原生采集 · v${info.version}`
      : `非管理员权限 · v${info.version}`
  } catch {
    runtimeLabel.value = '原生采集模式'
  }
})
</script>

<template>
  <XSpecWorkspace
    :provider="provider"
    :runtime-label="runtimeLabel"
    frame-class="h-full w-full rounded-none"
  />
</template>
