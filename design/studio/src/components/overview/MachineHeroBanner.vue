<script setup lang="ts">
import type { HardwareProfile, HealthSummary } from '@speclens/contracts'
import { Laptop, Monitor, RefreshCw } from 'lucide-vue-next'
import { computed } from 'vue'

const props = defineProps<{
  profile: HardwareProfile
  health: HealthSummary
  scanning: boolean
}>()

const emit = defineEmits<{
  rescan: []
}>()

const scoreStyle = computed(() => {
  if (props.health.status === 'critical') {
    return {
      bg: 'var(--sl-rose-soft)',
      border: 'var(--sl-rose-border)',
      color: 'var(--sl-rose)',
      label: '需关注',
    }
  }
  if (props.health.status === 'warning') {
    return {
      bg: 'var(--sl-amber-soft)',
      border: 'var(--sl-amber-border)',
      color: 'var(--sl-amber)',
      label: '建议检查',
    }
  }
  return {
    bg: 'var(--sl-emerald-soft)',
    border: 'var(--sl-emerald-border)',
    color: 'var(--sl-emerald)',
    label: '状态健康',
  }
})
</script>

<template>
  <section class="sl-card flex flex-wrap items-center justify-between gap-4 px-5 py-4">
    <div class="flex min-w-0 items-center gap-3.5">
      <div
        class="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl border"
        style="background: var(--sl-surface-muted); border-color: var(--sl-border); color: var(--sl-text)"
      >
        <Laptop v-if="profile.category === 'laptop'" class="h-5 w-5" />
        <Monitor v-else class="h-5 w-5" />
      </div>
      <div class="min-w-0">
        <div class="flex flex-wrap items-center gap-2">
          <h1 class="truncate text-[16px] font-semibold tracking-tight" style="color: var(--sl-text)">
            {{ profile.displayName }}
          </h1>
          <span
            class="rounded-md px-2 py-0.5 text-[11px] font-medium"
            style="background: var(--sl-surface-muted); color: var(--sl-text-secondary)"
          >
            {{ profile.os.name }} {{ profile.os.edition }}
          </span>
        </div>
        <p class="mt-0.5 truncate text-[12px]" style="color: var(--sl-text-muted)">
          {{ profile.subtitle }}
          <span class="mx-1.5 opacity-40">·</span>
          <span class="tabular-nums">Build {{ profile.os.build }}</span>
          <span class="mx-1.5 opacity-40">·</span>
          <span class="tabular-nums">已运行 {{ profile.os.uptimeLabel }}</span>
        </p>
      </div>
    </div>

    <div class="flex shrink-0 items-center gap-2.5">
      <div
        class="flex items-center gap-2.5 rounded-xl border px-3 py-1.5"
        :style="{ background: scoreStyle.bg, borderColor: scoreStyle.border }"
      >
        <span class="font-mono-num text-[20px] font-semibold leading-none" :style="{ color: scoreStyle.color }">
          {{ health.score }}
        </span>
        <div class="flex flex-col leading-tight">
          <span class="text-[11px] font-semibold" :style="{ color: scoreStyle.color }">{{ scoreStyle.label }}</span>
          <span class="text-[10px] tabular-nums" style="color: var(--sl-text-secondary)">
            {{ health.issueCount > 0 ? `${health.issueCount} 项提示` : '0 项异常' }}
          </span>
        </div>
      </div>

      <button
        type="button"
        :disabled="scanning"
        class="inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-lg border px-3 text-[12px] font-medium transition-colors disabled:opacity-60"
        style="background: var(--sl-surface); border-color: var(--sl-border); color: var(--sl-text)"
        @click="emit('rescan')"
      >
        <RefreshCw class="h-3.5 w-3.5" :class="{ 'animate-spin': scanning }" />
        <span>重新体检</span>
      </button>
    </div>
  </section>
</template>
