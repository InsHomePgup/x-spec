<script setup lang="ts">
import { MOCK_SCENARIOS, type MockScenarioId, type SensorAccessMode } from '@x-spec/contracts'
import { Monitor, Moon, Palette, ShieldCheck, ShieldOff, Sun } from 'lucide-vue-next'
import type { ViewportPreset } from '../../composables/useXSpec'
import type { ThemeMode } from '../../composables/useTheme'

defineProps<{
  scenarioId: MockScenarioId
  viewportPreset: ViewportPreset
  sensorMode: SensorAccessMode
  theme: ThemeMode
  brandName: string
  disabled?: boolean
}>()

const emit = defineEmits<{
  'update:scenario': [id: MockScenarioId]
  'update:viewport': [preset: ViewportPreset]
  'update:sensor': [mode: SensorAccessMode]
  'open-logo': []
  'toggle-theme': []
}>()

const VIEWPORTS: { id: ViewportPreset; label: string }[] = [
  { id: 'standard', label: '1080×720' },
  { id: 'compact', label: '960×640 最小' },
  { id: 'full', label: '全屏' },
]
</script>

<template>
  <header
    class="flex flex-wrap items-center justify-between gap-2 border-b px-4 py-2 text-xs"
    style="background: var(--xs-surface); border-color: var(--xs-border); color: var(--xs-text-secondary)"
  >
    <div class="flex items-center gap-2.5">
      <span
        class="inline-flex items-center rounded-md border px-2 py-0.5 font-medium tracking-tight"
        style="background: var(--xs-accent-soft); border-color: var(--xs-accent-border); color: var(--xs-accent)"
      >
        UI 设计稿 · Mock
      </span>
      <div class="flex items-center gap-1 rounded-lg p-0.5" style="background: var(--xs-surface-muted)">
        <button
          v-for="item in MOCK_SCENARIOS"
          :key="item.id"
          type="button"
          :disabled="disabled"
          :title="item.description"
          class="cursor-pointer rounded-md px-2.5 py-1 transition-all disabled:opacity-50"
          :style="
            scenarioId === item.id
              ? { background: 'var(--xs-surface)', color: 'var(--xs-text)', boxShadow: '0 1px 2px rgba(0,0,0,0.08)' }
              : { color: 'var(--xs-text-muted)' }
          "
          @click="emit('update:scenario', item.id)"
        >
          {{ item.shortLabel }}
        </button>
      </div>
    </div>

    <div class="flex flex-wrap items-center gap-2">
      <div class="flex items-center gap-1 rounded-lg p-0.5" style="background: var(--xs-surface-muted)">
        <Monitor class="ml-1.5 mr-0.5 h-3.5 w-3.5 opacity-60" />
        <button
          v-for="vp in VIEWPORTS"
          :key="vp.id"
          type="button"
          class="cursor-pointer rounded-md px-2 py-1 font-mono-num text-[11px] transition-all"
          :style="
            viewportPreset === vp.id
              ? { background: 'var(--xs-surface)', color: 'var(--xs-text)', boxShadow: '0 1px 2px rgba(0,0,0,0.08)' }
              : { color: 'var(--xs-text-muted)' }
          "
          @click="emit('update:viewport', vp.id)"
        >
          {{ vp.label }}
        </button>
      </div>

      <button
        type="button"
        class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 py-1 transition-colors"
        :style="
          sensorMode === 'deep'
            ? { background: 'var(--xs-emerald-soft)', borderColor: 'var(--xs-emerald-border)', color: 'var(--xs-emerald)' }
            : { background: 'var(--xs-surface-muted)', borderColor: 'var(--xs-border)', color: 'var(--xs-text-secondary)' }
        "
        :title="sensorMode === 'deep' ? '当前模拟授权 PawnIO 深度传感' : '当前模拟无驱动基础模式'"
        @click="emit('update:sensor', sensorMode === 'deep' ? 'basic' : 'deep')"
      >
        <ShieldCheck v-if="sensorMode === 'deep'" class="h-3.5 w-3.5" />
        <ShieldOff v-else class="h-3.5 w-3.5" />
        <span>{{ sensorMode === 'deep' ? '深度传感' : '基础无驱动' }}</span>
      </button>

      <button
        type="button"
        class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 py-1 transition-colors hover:border-[var(--xs-accent-border)]"
        style="background: var(--xs-surface); border-color: var(--xs-border); color: var(--xs-text)"
        @click="emit('open-logo')"
      >
        <Palette class="h-3.5 w-3.5" style="color: var(--xs-accent)" />
        <span>Logo · {{ brandName }}</span>
      </button>

      <button
        type="button"
        class="inline-flex cursor-pointer items-center gap-1 rounded-lg border px-2 py-1 transition-colors hover:opacity-80"
        style="background: var(--xs-surface); border-color: var(--xs-border); color: var(--xs-text-secondary)"
        :title="theme === 'light' ? '切换深色模式' : '切换浅色模式'"
        @click="emit('toggle-theme')"
      >
        <Sun v-if="theme === 'dark'" class="h-3.5 w-3.5" />
        <Moon v-else class="h-3.5 w-3.5" />
      </button>
    </div>
  </header>
</template>
