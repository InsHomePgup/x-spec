<script setup lang="ts">
import type { HardwareProvider, MockScenarioId } from '@x-spec/contracts'
import { computed, ref } from 'vue'
import ExportCardModal from './components/export/ExportCardModal.vue'
import AppTitleBar from './components/layout/AppTitleBar.vue'
import SettingsModal from './components/settings/SettingsModal.vue'
import { useBrandPreset } from './composables/useBrandPreset'
import { useTheme } from './composables/useTheme'
import { useXSpec } from './composables/useXSpec'
import BenchmarkView from './views/BenchmarkView.vue'
import DetailsView from './views/DetailsView.vue'
import OverviewView from './views/OverviewView.vue'
import VitalsView from './views/VitalsView.vue'

const props = withDefaults(
  defineProps<{
    provider: HardwareProvider
    initialScenario?: MockScenarioId
    runtimeLabel?: string
    frameClass?: string
  }>(),
  {
    initialScenario: 'workstation-desktop',
    runtimeLabel: '管理员模式（Mock）',
    frameClass: 'h-full w-full rounded-none',
  },
)

const { theme, toggleTheme, setTheme } = useTheme()
const { brandPresetId, activePreset, setBrandPreset } = useBrandPreset()
const xs = useXSpec(props.provider, props.initialScenario)

const exportOpen = ref(false)
const settingsOpen = ref(false)
const detailCategory = ref<string>('cpu')

const isBenchmarkRunning = computed(() => xs.benchmarkProgress.value.running)

function openDetailsCategory(category: string) {
  detailCategory.value = category
  xs.activeTab.value = 'details'
}

defineExpose({
  loadScenario: xs.loadScenario,
  isBenchmarkRunning,
})
</script>

<template>
  <div
    data-app-window
    class="flex flex-col overflow-hidden transition-all duration-200"
    :class="frameClass"
    style="background: var(--xs-bg); box-shadow: var(--xs-window-shadow)"
  >
    <AppTitleBar
      :active-tab="xs.activeTab.value"
      :theme="theme"
      :brand-preset="brandPresetId"
      @update:tab="xs.activeTab.value = $event"
      @open-export="exportOpen = true"
      @open-settings="settingsOpen = true"
      @toggle-theme="toggleTheme"
    />

    <main data-app-main class="min-h-0 flex-1 overflow-hidden px-5 py-3.5">
      <div
        v-if="xs.loadError.value"
        class="flex h-full flex-col items-center justify-center gap-3 text-center text-[13px]"
        style="color: var(--xs-text-secondary)"
      >
        <p>{{ xs.loadError.value }}</p>
        <button
          type="button"
          class="cursor-pointer rounded-lg px-3.5 py-1.5 text-[12px] font-medium"
          style="background: var(--xs-accent); color: var(--xs-on-accent, #ffffff)"
          @click="xs.rescan"
        >
          重试读取
        </button>
      </div>

      <div
        v-else-if="!xs.profile.value"
        class="flex h-full items-center justify-center text-[13px]"
        style="color: var(--xs-text-muted)"
      >
        {{ provider.mode === 'tauri' ? '正在采集本机硬件信息…' : '正在加载模拟硬件快照…' }}
      </div>

      <OverviewView
        v-else-if="xs.activeTab.value === 'overview'"
        :profile="xs.profile.value"
        :scanning="xs.scanning.value"
        @rescan="xs.rescan"
        @toast="xs.showToast"
        @open-details="openDetailsCategory"
      />

      <DetailsView
        v-else-if="xs.activeTab.value === 'details'"
        :profile="xs.profile.value"
        :initial-category="detailCategory"
      />

      <BenchmarkView
        v-else-if="xs.activeTab.value === 'benchmark'"
        :profile="xs.profile.value"
        :result="xs.benchmarkResult.value"
        :progress="xs.benchmarkProgress.value"
        @run="xs.startBenchmark"
        @toast="xs.showToast"
      />

      <VitalsView
        v-else-if="xs.activeTab.value === 'vitals'"
        :profile="xs.profile.value"
        :history="xs.vitalsHistory.value"
        :latest="xs.latestVitals.value"
        :stress-snapshot="xs.stressSnapshot.value"
        @start-stress="xs.startStressTest"
        @stop-stress="xs.stopStressTest"
      />
    </main>

    <footer
      class="flex h-8 shrink-0 items-center justify-between border-t px-4 text-[11px]"
      style="background: var(--xs-surface); border-color: var(--xs-border); color: var(--xs-text-muted)"
    >
      <div class="flex items-center gap-2 truncate">
        <span class="inline-block h-1.5 w-1.5 rounded-full" style="background: var(--xs-emerald)" />
        <span class="truncate">{{ runtimeLabel }}</span>
      </div>
      <span class="shrink-0 font-mono-num">
        {{ xs.profile.value ? (xs.profile.value.category === 'laptop' ? '笔记本' : '台式机') : '--' }} · 采集于 {{ xs.profile.value?.collectedAt ?? '--' }} · MIT
      </span>
    </footer>

    <ExportCardModal
      v-if="xs.profile.value"
      :open="exportOpen"
      :profile="xs.profile.value"
      :benchmark="xs.benchmarkResult.value"
      :markdown="xs.getMarkdownReport()"
      :brand-preset="activePreset"
      @close="exportOpen = false"
      @toast="xs.showToast"
    />

    <SettingsModal
      :open="settingsOpen"
      :theme="theme"
      :brand-preset="brandPresetId"
      @close="settingsOpen = false"
      @update:theme="setTheme"
      @update:brand="(id) => { setBrandPreset(id); xs.showToast('已切换应用图标与主色调') }"
    />

    <Transition
      enter-active-class="transition duration-150 ease-out"
      enter-from-class="translate-y-2 opacity-0"
      leave-active-class="transition duration-150 ease-in"
      leave-to-class="translate-y-2 opacity-0"
    >
      <div
        v-if="xs.toastMessage.value"
        class="pointer-events-none fixed bottom-5 left-1/2 z-50 -translate-x-1/2 rounded-lg border px-3.5 py-2 text-[12px] font-medium shadow-lg"
        style="background: var(--xs-surface); border-color: var(--xs-border); color: var(--xs-text)"
      >
        {{ xs.toastMessage.value }}
      </div>
    </Transition>
  </div>
</template>
