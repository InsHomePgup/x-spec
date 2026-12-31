<script setup lang="ts">
import type { BenchmarkSubScore } from '@x-spec/contracts'

defineProps<{
  subScores: BenchmarkSubScore[]
}>()

function barColor(score: number): string {
  if (score >= 80) return 'var(--xs-accent)'
  if (score >= 55) return 'var(--xs-emerald)'
  return 'var(--xs-amber)'
}
</script>

<template>
  <section class="grid grid-cols-2 gap-2.5 md:grid-cols-3 lg:grid-cols-5">
    <div
      v-for="item in subScores"
      :key="item.key"
      class="xs-card flex min-w-0 flex-col justify-between p-3.5"
    >
      <div>
        <div class="flex items-center justify-between gap-2">
          <span class="truncate text-[11.5px] font-medium" style="color: var(--xs-text-muted)">{{ item.label }}</span>
          <span class="font-mono-num text-[15px] font-semibold leading-none" :style="{ color: barColor(item.score) }">
            {{ item.score }}
          </span>
        </div>
        <p class="mt-2 truncate font-mono-num text-[14.5px] font-semibold tracking-tight" style="color: var(--xs-text)">
          {{ item.primaryMetric }}
        </p>
        <p class="mt-1 truncate text-[11px]" :title="item.secondaryMetric" style="color: var(--xs-text-secondary)">
          {{ item.secondaryMetric }}
        </p>
      </div>

      <div class="mt-3 border-t pt-2" style="border-color: var(--xs-border-subtle)">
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
              width: `${Math.min(100, Math.round(item.reference.percentOfRef / 2))}%`,
              background: barColor(item.score),
            }"
          />
        </div>
        <p class="mt-1 text-[10px] tabular-nums" style="color: var(--xs-text-muted)">超过 {{ item.percentile }}% 设备</p>
      </div>
    </div>
  </section>
</template>
