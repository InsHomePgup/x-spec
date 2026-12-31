<script setup lang="ts">
import { computed, ref } from 'vue'
import ExportCardModal from './components/export/ExportCardModal.vue'
import AppTitleBar from './components/layout/AppTitleBar.vue'
import StudioToolbar from './components/studio/StudioToolbar.vue'
import { useSpecLens } from './composables/useSpecLens'
import { useTheme } from './composables/useTheme'
import BenchmarkView from './views/BenchmarkView.vue'
import DetailsView from './views/DetailsView.vue'
import OverviewView from './views/OverviewView.vue'
import VitalsView from './views/VitalsView.vue'

const { theme, toggleTheme } = useTheme()
const sl = useSpecLens()

const exportOpen = ref(false)
const detailCategory = ref<string>('cpu')

const frameClass = computed(() => {
  if (sl.viewportPreset.value === 'full') return 'h-full w-full rounded-none'
  if (sl.viewportPreset.value === 'compact') return 'h-[600px] w-[880px] max-w-full rounded-[14px]'
  return 'h-[720px] w-[1080px] max-w-full rounded-[14px]'
})

function openDetailsCategory(category: string) {
  detailCategory.value = category
  sl.activeTab.value = 'details'
}
</script>

<template>
  <div class="flex h-full flex-col overflow-hidden" style="background: var(--sl-canvas)">
    <StudioToolbar
      :scenario-id="sl.scenarioId.value"
      :viewport-preset="sl.viewportPreset.value"
      :sensor-mode="sl.sensorMode.value"
      :theme="theme"
      :disabled="sl.benchmarkProgress.value.running"
      @update:scenario="sl.loadScenario"
      @update:viewport="sl.viewportPreset.value = $event"
      @update:sensor="sl.setSensorMode"
      @toggle-theme="toggleTheme"
    />

    <div
      class="flex min-h-0 flex-1 items-center justify-center overflow-auto"
      :class="sl.viewportPreset.value === 'full' ? 'p-0' : 'p-4 md:p-6'"
    >
      <div
        class="flex flex-col overflow-hidden transition-all duration-200"
        :class="frameClass"
        style="background: var(--sl-bg); box-shadow: var(--sl-window-shadow)"
      >
        <AppTitleBar
          :active-tab="sl.activeTab.value"
          :theme="theme"
          :issue-count="sl.health.value?.issueCount ?? 0"
          @update:tab="sl.activeTab.value = $event"
          @open-export="exportOpen = true"
          @toggle-theme="toggleTheme"
        />

        <main class="sl-scroll min-h-0 flex-1 overflow-y-auto px-5 py-4">
          <div v-if="!sl.profile.value || !sl.health.value" class="flex h-full items-center justify-center text-[13px]" style="color: var(--sl-text-muted)">
            正在加载模拟硬件快照…
          </div>

          <OverviewView
            v-else-if="sl.activeTab.value === 'overview'"
            :profile="sl.profile.value"
            :health="sl.health.value"
            :scanning="sl.scanning.value"
            :composite-score="sl.benchmarkResult.value?.compositeScore ?? null"
            @rescan="sl.rescan"
            @open-details="openDetailsCategory"
            @open-benchmark="sl.activeTab.value = 'benchmark'"
          />

          <DetailsView
            v-else-if="sl.activeTab.value === 'details'"
            :profile="sl.profile.value"
            :initial-category="detailCategory"
          />

          <BenchmarkView
            v-else-if="sl.activeTab.value === 'benchmark'"
            :result="sl.benchmarkResult.value"
            :progress="sl.benchmarkProgress.value"
            @run="sl.startBenchmark"
          />

          <VitalsView
            v-else-if="sl.activeTab.value === 'vitals'"
            :profile="sl.profile.value"
            :sensor-mode="sl.sensorMode.value"
            :history="sl.vitalsHistory.value"
            :latest="sl.latestVitals.value"
            :stress-snapshot="sl.stressSnapshot.value"
            @update:sensor="sl.setSensorMode"
            @start-stress="sl.startStressTest"
            @stop-stress="sl.stopStressTest"
          />
        </main>

        <footer
          class="flex h-8 shrink-0 items-center justify-between border-t px-4 text-[11px]"
          style="background: var(--sl-surface); border-color: var(--sl-border); color: var(--sl-text-muted)"
        >
          <div class="flex items-center gap-2 truncate">
            <span class="inline-block h-1.5 w-1.5 rounded-full" :style="{ background: sl.sensorMode.value === 'deep' ? 'var(--sl-emerald)' : 'var(--sl-amber)' }" />
            <span class="truncate">{{ sl.sensorMode.value === 'deep' ? '深度传感（Mock）' : '基础无驱动（Mock）' }}</span>
          </div>
          <span class="shrink-0 font-mono-num">
            采集于 {{ sl.profile.value?.collectedAt ?? '--' }} · MIT
          </span>
        </footer>
      </div>
    </div>

    <ExportCardModal
      v-if="sl.profile.value && sl.health.value"
      :open="exportOpen"
      :profile="sl.profile.value"
      :health="sl.health.value"
      :benchmark="sl.benchmarkResult.value"
      :markdown="sl.getMarkdownReport()"
      @close="exportOpen = false"
      @toast="sl.showToast"
    />

    <Transition
      enter-active-class="transition duration-150 ease-out"
      enter-from-class="translate-y-2 opacity-0"
      leave-active-class="transition duration-150 ease-in"
      leave-to-class="translate-y-2 opacity-0"
    >
      <div
        v-if="sl.toastMessage.value"
        class="pointer-events-none fixed bottom-5 left-1/2 z-50 -translate-x-1/2 rounded-lg border px-3.5 py-2 text-[12px] font-medium shadow-lg"
        style="background: var(--sl-surface); border-color: var(--sl-border); color: var(--sl-text)"
      >
        {{ sl.toastMessage.value }}
      </div>
    </Transition>
  </div>
</template>
