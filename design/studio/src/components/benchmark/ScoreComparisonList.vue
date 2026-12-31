<script setup lang="ts">
import type { BenchmarkSubScore } from '@speclens/contracts'

defineProps<{
  subScores: BenchmarkSubScore[]
}>()

function barColor(score: number): string {
  if (score >= 80) return 'var(--sl-accent)'
  if (score >= 55) return 'var(--sl-emerald)'
  return 'var(--sl-amber)'
}
</script>

<template>
  <section class="grid grid-cols-1 gap-3 md:grid-cols-2">
    <div
      v-for="item in subScores"
      :key="item.key"
      class="sl-card flex flex-col justify-between p-4"
    >
      <div class="flex items-start justify-between gap-3">
        <div>
          <p class="text-[12px] font-medium" style="color: var(--sl-text-muted)">{{ item.label }}</p>
          <p class="mt-1 font-mono-num text-[18px] font-semibold tracking-tight" style="color: var(--sl-text)">
            {{ item.primaryMetric }}
          </p>
          <p class="mt-0.5 text-[11.5px]" style="color: var(--sl-text-secondary)">{{ item.secondaryMetric }}</p>
        </div>
        <div class="text-right">
          <span class="font-mono-num text-[20px] font-semibold leading-none" :style="{ color: barColor(item.score) }">
            {{ item.score }}
          </span>
          <p class="mt-1 text-[10.5px] tabular-nums" style="color: var(--sl-text-muted)">超过 {{ item.percentile }}%</p>
        </div>
      </div>

      <div class="mt-3.5 border-t pt-2.5" style="border-color: var(--sl-border-subtle)">
        <div class="flex items-center justify-between text-[11px]">
          <span style="color: var(--sl-text-muted)">{{ item.reference.label }}</span>
          <span
            class="font-mono-num font-medium"
            :style="{ color: item.reference.percentOfRef >= 100 ? 'var(--sl-emerald)' : 'var(--sl-amber)' }"
          >
            {{ item.reference.note }}
          </span>
        </div>
        <div class="mt-1.5 h-1.5 w-full overflow-hidden rounded-full" style="background: var(--sl-surface-muted)">
          <div
            class="h-full rounded-full transition-all duration-500"
            :style="{
              width: `${Math.min(100, Math.round(item.reference.percentOfRef / 2))}%`,
              background: barColor(item.score),
            }"
          />
        </div>
      </div>
    </div>
  </section>
</template>
