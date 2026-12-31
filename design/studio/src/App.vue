<script setup lang="ts">
import { MockHardwareProvider, type MockScenarioId } from '@x-spec/contracts'
import { XSpecWorkspace, useTheme, type ViewportPreset } from '@x-spec/ui'
import { computed, ref } from 'vue'
import StudioToolbar from './components/studio/StudioToolbar.vue'

const { theme, toggleTheme } = useTheme()
const mockProvider = new MockHardwareProvider()

const workspaceRef = ref<InstanceType<typeof XSpecWorkspace> | null>(null)
const scenarioId = ref<MockScenarioId>('workstation-desktop')
const viewportPreset = ref<ViewportPreset>('standard')

const frameClass = computed(() => {
  if (viewportPreset.value === 'full') return 'h-full w-full rounded-none'
  if (viewportPreset.value === 'compact') return 'h-[640px] w-[960px] max-w-full rounded-[14px]'
  return 'h-[720px] w-[1080px] max-w-full rounded-[14px]'
})

function handleScenarioChange(id: MockScenarioId) {
  scenarioId.value = id
  workspaceRef.value?.loadScenario(id)
}
</script>

<template>
  <div class="flex h-full flex-col overflow-hidden" style="background: var(--xs-canvas)">
    <StudioToolbar
      :scenario-id="scenarioId"
      :viewport-preset="viewportPreset"
      :theme="theme"
      :disabled="workspaceRef?.isBenchmarkRunning ?? false"
      @update:scenario="handleScenarioChange"
      @update:viewport="viewportPreset = $event"
      @toggle-theme="toggleTheme"
    />

    <div
      class="flex min-h-0 flex-1 items-center justify-center overflow-hidden"
      :class="viewportPreset === 'full' ? 'p-0' : 'p-3'"
    >
      <XSpecWorkspace
        ref="workspaceRef"
        :provider="mockProvider"
        :initial-scenario="scenarioId"
        :frame-class="frameClass"
        runtime-label="管理员模式（Mock）"
      />
    </div>
  </div>
</template>
