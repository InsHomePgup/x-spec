<script setup lang="ts">
import type { WorkloadRating, WorkloadTier } from '@x-spec/contracts'

defineProps<{
  workloads: WorkloadRating[]
}>()

function tierStyle(tier: WorkloadTier) {
  if (tier === 'abundant' || tier === 'smooth') {
    return {
      bg: 'var(--xs-emerald-soft)',
      border: 'var(--xs-emerald-border)',
      color: 'var(--xs-emerald)',
    }
  }
  if (tier === 'capable') {
    return {
      bg: 'var(--xs-amber-soft)',
      border: 'var(--xs-amber-border)',
      color: 'var(--xs-amber)',
    }
  }
  return {
    bg: 'var(--xs-rose-soft)',
    border: 'var(--xs-rose-border)',
    color: 'var(--xs-rose)',
  }
}
</script>

<template>
  <section class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
    <div v-for="item in workloads" :key="item.id" class="xs-card p-3.5">
      <div class="flex items-center justify-between gap-2">
        <span class="text-[12.5px] font-semibold" style="color: var(--xs-text)">{{ item.label }}</span>
        <span
          class="rounded-md border px-1.5 py-0.5 text-[10.5px] font-medium"
          :style="{
            background: tierStyle(item.tier).bg,
            borderColor: tierStyle(item.tier).border,
            color: tierStyle(item.tier).color,
          }"
        >
          {{ item.tierLabel }}
        </span>
      </div>
      <p class="mt-2 text-[11.5px] leading-relaxed" style="color: var(--xs-text-secondary)">
        {{ item.summary }}
      </p>
    </div>
  </section>
</template>
