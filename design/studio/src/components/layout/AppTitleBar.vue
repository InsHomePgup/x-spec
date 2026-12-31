<script setup lang="ts">
import { Activity, Cpu, Gauge, LayoutGrid, Moon, Share2, Sun } from 'lucide-vue-next'
import type { AppTab } from '../../composables/useXSpec'
import type { ThemeMode } from '../../composables/useTheme'

defineProps<{
  activeTab: AppTab
  theme: ThemeMode
}>()

const emit = defineEmits<{
  'update:tab': [tab: AppTab]
  'open-export': []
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
      <div
        class="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg"
        style="background: var(--xs-accent); color: #ffffff"
        aria-hidden="true"
      >
        <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
          <rect x="3.5" y="3.5" width="17" height="17" rx="4" opacity="0.45" />
          <path d="M8 8l8 8M16 8l-8 8" />
          <circle cx="12" cy="12" r="2" fill="currentColor" stroke="none" />
        </svg>
      </div>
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
    </div>
  </div>
</template>
