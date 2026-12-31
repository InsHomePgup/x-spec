<script setup lang="ts">
import { Activity, Cpu, Gauge, LayoutGrid, Moon, Share2, Sun } from 'lucide-vue-next'
import type { AppTab } from '../../composables/useSpecLens'
import type { ThemeMode } from '../../composables/useTheme'

defineProps<{
  activeTab: AppTab
  theme: ThemeMode
  issueCount: number
}>()

const emit = defineEmits<{
  'update:tab': [tab: AppTab]
  'open-export': []
  'toggle-theme': []
}>()

const TABS: { id: AppTab; label: string; icon: typeof LayoutGrid }[] = [
  { id: 'overview', label: '总览体检', icon: LayoutGrid },
  { id: 'details', label: '硬件详情', icon: Cpu },
  { id: 'benchmark', label: '快速跑分', icon: Gauge },
  { id: 'vitals', label: '实时与散热', icon: Activity },
]
</script>

<template>
  <div
    class="flex h-13 shrink-0 items-center justify-between gap-3 border-b px-4"
    style="background: var(--sl-surface); border-color: var(--sl-border)"
  >
    <div class="flex min-w-0 items-center gap-2.5">
      <div
        class="flex h-7 w-7 shrink-0 items-center justify-center rounded-lg"
        style="background: var(--sl-accent); color: #ffffff"
      >
        <svg viewBox="0 0 24 24" class="h-4 w-4" fill="none" stroke="currentColor" stroke-width="2">
          <rect x="4" y="4" width="16" height="16" rx="4" />
          <circle cx="12" cy="12" r="3.5" />
          <path d="M12 4v2M12 18v2M4 12h2M18 12h2" />
        </svg>
      </div>
      <div class="flex items-baseline gap-1.5">
        <span class="text-[14px] font-semibold tracking-tight" style="color: var(--sl-text)">SpecLens</span>
        <span class="hidden text-[11px] font-mono-num sm:inline" style="color: var(--sl-text-muted)">v0.1</span>
      </div>
    </div>

    <nav
      class="flex items-center gap-0.5 rounded-lg p-0.5"
      style="background: var(--sl-surface-muted)"
      aria-label="主导航"
    >
      <button
        v-for="tab in TABS"
        :key="tab.id"
        type="button"
        class="inline-flex cursor-pointer items-center gap-1.5 whitespace-nowrap rounded-md px-2.5 py-1.5 text-[12px] font-medium transition-all"
        :style="
          activeTab === tab.id
            ? { background: 'var(--sl-surface)', color: 'var(--sl-text)', boxShadow: '0 1px 2px rgba(16,24,40,0.08)' }
            : { color: 'var(--sl-text-muted)' }
        "
        @click="emit('update:tab', tab.id)"
      >
        <component :is="tab.icon" class="h-3.5 w-3.5 shrink-0" />
        <span>{{ tab.label }}</span>
        <span
          v-if="tab.id === 'overview' && issueCount > 0"
          class="inline-flex h-4 min-w-4 items-center justify-center rounded-full px-1 font-mono-num text-[10px] font-semibold"
          style="background: var(--sl-amber-soft); color: var(--sl-amber)"
        >
          {{ issueCount }}
        </span>
      </button>
    </nav>

    <div class="flex shrink-0 items-center gap-1.5">
      <button
        type="button"
        class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border px-2.5 py-1.5 text-[12px] font-medium transition-colors"
        style="background: var(--sl-surface); border-color: var(--sl-border); color: var(--sl-text)"
        @click="emit('open-export')"
      >
        <Share2 class="h-3.5 w-3.5" style="color: var(--sl-text-secondary)" />
        <span class="hidden sm:inline">导出配置图</span>
      </button>
      <button
        type="button"
        class="inline-flex h-8 w-8 cursor-pointer items-center justify-center rounded-lg border transition-colors"
        style="background: var(--sl-surface); border-color: var(--sl-border); color: var(--sl-text-secondary)"
        :title="theme === 'light' ? '切换深色模式' : '切换浅色模式'"
        @click="emit('toggle-theme')"
      >
        <Sun v-if="theme === 'dark'" class="h-3.5 w-3.5" />
        <Moon v-else class="h-3.5 w-3.5" />
      </button>
    </div>
  </div>
</template>
