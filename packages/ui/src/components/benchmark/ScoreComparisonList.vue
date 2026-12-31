<script setup lang="ts">
import type { BenchmarkSubScore } from '@x-spec/contracts'

defineProps<{
  subScores: BenchmarkSubScore[]
}>()

function barColor(score: number): string {
  if (score >= 13000) return 'var(--xs-accent)'
  if (score >= 8500) return 'var(--xs-emerald)'
  return 'var(--xs-amber)'
}
</script>

<template>
  <section class="grid grid-cols-5 gap-2.5">
    <div
      v-for="item in subScores"
      :key="item.key"
      class="xs-card flex min-w-0 flex-col justify-between p-3"
    >
      <div>
        <div class="flex items-center justify-between gap-1">
          <span class="truncate text-[11.5px] font-medium" style="color: var(--xs-text-muted)">{{ item.label }}</span>
          <span class="shrink-0 rounded px-1 py-0.5 font-mono-num text-[9.5px]" style="background: var(--xs-surface-muted); color: var(--xs-text-muted)">
            {{ item.weightPercent }}%
          </span>
        </div>
        <p class="mt-1.5 font-mono-num text-[18px] font-semibold leading-tight tracking-tight" :style="{ color: barColor(item.score) }">
          {{ item.score.toLocaleString('en-US') }}
        </p>
        <p class="mt-1 truncate font-mono-num text-[11.5px] font-medium" style="color: var(--xs-text)">
          {{ item.primaryMetric }}
        </p>
        <p class="mt-0.5 truncate text-[10.5px]" :title="item.secondaryMetric" style="color: var(--xs-text-secondary)">
          {{ item.secondaryMetric }}
        </p>
      </div>

      <div class="mt-2.5 border-t pt-2" style="border-color: var(--xs-border-subtle)">
        <div class="flex items-center justify-between gap-1 text-[10.5px]">
          <span class="truncate" style="color: var(--xs-text-muted)">{{ item.reference.label }}</span>
          <span
            class="shrink-0 font-mono-num font-medium"
            :style="{ color: item.reference.percentOfRef >= 100 ? 'var(--xs-emerald)' : 'var(--xs-amber)' }"
          >
            {{ item.reference.note }}
          </span>
        </div>
        <div class="mt-1.5 h-1.5 w-full overflow-hidden rounded-full" style="background: var(--xs-surface-muted)">
          <div
            class="h-full rounded-full transition-all duration-500"
            :style="{
              width: `${Math.min(100, Math.round((item.score / 25000) * 100))}%`,
              background: barColor(item.score),
            }"
          />
        </div>
      </div>
    </div>
  </section>
</template>
