<script setup lang="ts">
import type { HealthSummary, Severity } from '@speclens/contracts'
import { AlertCircle, AlertTriangle, CheckCircle2, ChevronDown, Info } from 'lucide-vue-next'
import { ref } from 'vue'

defineProps<{
  health: HealthSummary
}>()

const expanded = ref(true)

function severityMeta(severity: Exclude<Severity, 'healthy'>) {
  if (severity === 'critical') {
    return {
      icon: AlertCircle,
      color: 'var(--sl-rose)',
      soft: 'var(--sl-rose-soft)',
      border: 'var(--sl-rose-border)',
    }
  }
  if (severity === 'warning') {
    return {
      icon: AlertTriangle,
      color: 'var(--sl-amber)',
      soft: 'var(--sl-amber-soft)',
      border: 'var(--sl-amber-border)',
    }
  }
  return {
    icon: Info,
    color: 'var(--sl-info)',
    soft: 'var(--sl-info-soft)',
    border: 'var(--sl-info-border)',
  }
}
</script>

<template>
  <section
    v-if="health.issueCount === 0"
    class="flex items-center justify-between gap-3 rounded-xl border px-4 py-2.5 text-[12px]"
    style="background: var(--sl-emerald-soft); border-color: var(--sl-emerald-border); color: var(--sl-emerald)"
  >
    <div class="flex items-center gap-2 font-medium">
      <CheckCircle2 class="h-4 w-4 shrink-0" />
      <span>{{ health.headline }}</span>
    </div>
    <span class="hidden text-[11px] opacity-80 sm:inline">双通道 · 满速链路 · 硬盘与电池健康</span>
  </section>

  <section v-else class="sl-card overflow-hidden">
    <button
      type="button"
      class="flex w-full cursor-pointer items-center justify-between gap-3 px-4 py-2.5 text-left transition-colors"
      style="color: var(--sl-text)"
      @click="expanded = !expanded"
    >
      <div class="flex min-w-0 items-center gap-2">
        <AlertTriangle
          class="h-4 w-4 shrink-0"
          :style="{ color: health.criticalCount > 0 ? 'var(--sl-rose)' : 'var(--sl-amber)' }"
        />
        <span class="truncate text-[13px] font-semibold">{{ health.headline }}</span>
      </div>
      <div class="flex shrink-0 items-center gap-2 text-[11px]" style="color: var(--sl-text-muted)">
        <span class="hidden sm:inline">{{ expanded ? '收起建议' : '展开详情' }}</span>
        <ChevronDown
          class="h-4 w-4 transition-transform"
          :class="{ 'rotate-180': expanded }"
        />
      </div>
    </button>

    <div
      v-if="expanded"
      class="divide-y border-t"
      style="border-color: var(--sl-border-subtle)"
    >
      <div
        v-for="issue in health.issues"
        :key="issue.id"
        class="flex flex-col gap-1 px-4 py-2.5 sm:flex-row sm:items-start sm:justify-between sm:gap-4"
        style="border-color: var(--sl-border-subtle)"
      >
        <div class="flex min-w-0 items-start gap-2.5">
          <component
            :is="severityMeta(issue.severity).icon"
            class="mt-0.5 h-3.5 w-3.5 shrink-0"
            :style="{ color: severityMeta(issue.severity).color }"
          />
          <div class="min-w-0">
            <div class="flex flex-wrap items-center gap-2">
              <span class="text-[12.5px] font-medium" style="color: var(--sl-text)">{{ issue.title }}</span>
              <span
                class="rounded-md border px-1.5 py-0.2 font-mono-num text-[10.5px] font-medium"
                :style="{
                  background: severityMeta(issue.severity).soft,
                  borderColor: severityMeta(issue.severity).border,
                  color: severityMeta(issue.severity).color,
                }"
              >
                {{ issue.metricBadge }}
              </span>
            </div>
            <p class="mt-0.5 text-[11.5px] leading-relaxed" style="color: var(--sl-text-secondary)">
              {{ issue.detail }}
            </p>
          </div>
        </div>
        <p class="shrink-0 text-[11px] leading-relaxed sm:max-w-[260px] sm:text-right" style="color: var(--sl-text-muted)">
          建议：{{ issue.recommendation }}
        </p>
      </div>
    </div>
  </section>
</template>
