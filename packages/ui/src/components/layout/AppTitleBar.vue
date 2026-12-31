<script setup lang="ts">
import { Activity, Cpu, Gauge, LayoutGrid, Moon, Settings, Share2, Sun } from 'lucide-vue-next'
import type { BrandPresetId } from '../../composables/useBrandPreset'
import type { AppTab } from '../../composables/useXSpec'
import type { ThemeMode } from '../../composables/useTheme'
import BrandLogo from '../brand/BrandLogo.vue'

defineProps<{
  activeTab: AppTab
  theme: ThemeMode
  brandPreset: BrandPresetId
}>()

const emit = defineEmits<{
  'update:tab': [tab: AppTab]
  'open-export': []
  'open-settings': []
  'toggle-theme': []
}>()

const TABS: { id: AppTab; label: string; icon: typeof LayoutGrid }[] = [
  { id: 'overview', label: '硬件概览', icon: LayoutGrid },
  { id: 'details', label: '详细规格', icon: Cpu },
  { id: 'benchmark', label: '快速跑分', icon: Gauge },
  { id: 'vitals', label: '实时与散热', icon: Activity },
]
</script>

<template>
  <div
    class="flex h-13 shrink-0 items-center justify-between gap-3 border-b px-4"
    style="background: var(--xs-surface); border-color: var(--xs-border)"
  >
    <div class="flex min-w-0 items-center gap-2.5">
      <BrandLogo :preset="brandPreset" :size="28" />
      <div class="flex items-baseline gap-1.5">
        <span class="text-[14px] font-semibold tracking-tight" style="color: var(--xs-text)">X-Spec</span>
        <span class="hidden text-[11px] sm:inline" style="color: var(--xs-text-muted)">窗明几净</span>
      </div>
    </div>

    <nav
      class="flex items-center gap-0.5 rounded-lg p-0.5"
      style="background: var(--xs-surface-muted)"
      aria-label="主导航"
    >
      <button
        v-for="tab in TABS"
        :key="tab.id"
        type="button"
        class="inline-flex cursor-pointer items-center gap-1.5 whitespace-nowrap rounded-md px-2.5 py-1.5 text-[12px] font-medium transition-all"
        :style="
          activeTab === tab.id
            ? { background: 'var(--xs-surface)', color: 'var(--xs-text)', boxShadow: '0 1px 2px rgba(16,24,40,0.08)' }
            : { color: 'var(--xs-text-muted)' }
        "
        @click="emit('update:tab', tab.id)"
      >
        <component :is="tab.icon" class="h-3.5 w-3.5 shrink-0" />
        <span>{{ tab.label }}</span>
      </button>
    </nav>

    <div class="flex shrink-0 items-center gap-1.5">
      <button
        type="button"
        class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-[12px] font-medium transition-colors"
        style="background: var(--xs-surface); border-color: var(--xs-border); color: var(--xs-text)"
        @click="emit('open-export')"
      >
        <Share2 class="h-3.5 w-3.5" style="color: var(--xs-text-secondary)" />
        <span class="hidden sm:inline">导出配置图</span>
      </button>
      <button
        type="button"
        class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border transition-colors"
        style="background: var(--xs-surface); border-color: var(--xs-border); color: var(--xs-text-secondary)"
        :title="theme === 'light' ? '切换深色模式' : '切换浅色模式'"
        @click="emit('toggle-theme')"
      >
        <Sun v-if="theme === 'dark'" class="h-3.5 w-3.5" />
        <Moon v-else class="h-3.5 w-3.5" />
      </button>
      <button
        type="button"
        class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border transition-colors hover:border-[var(--xs-accent-border)]"
        style="background: var(--xs-surface); border-color: var(--xs-border); color: var(--xs-text-secondary)"
        title="设置（外观 / 图标 / 传感模式）"
        aria-label="打开设置"
        @click="emit('open-settings')"
      >
        <Settings class="h-3.5 w-3.5" />
      </button>
    </div>
  </div>
</template>
