<script setup lang="ts">
import type { WorkloadRating, WorkloadTier } from '@speclens/contracts'

defineProps<{
  workloads: WorkloadRating[]
}>()

function tierStyle(tier: WorkloadTier) {
  if (tier === 'abundant' || tier === 'smooth') {
    return {
      bg: 'var(--sl-emerald-soft)',
      border: 'var(--sl-emerald-border)',
      color: 'var(--sl-emerald)',
    }
  }
  if (tier === 'capable') {
    return {
      bg: 'var(--sl-amber-soft)',
      border: 'var(--sl-amber-border)',
      color: 'var(--sl-amber)',
    }
  }
  return {
    bg: 'var(--sl-rose-soft)',
    border: 'var(--sl-rose-border)',
    color: 'var(--sl-rose)',
  }
}
</script>

<template>
  <section class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
    <div v-for="item in workloads" :key="item.id" class="sl-card p-3.5">
      <div class="flex items-center justify-between gap-2">
        <span class="text-[12.5px] font-semibold" style="color: var(--sl-text)">{{ item.label }}</span>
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
      <p class="mt-2 text-[11.5px] leading-relaxed" style="color: var(--sl-text-secondary)">
        {{ item.summary }}
      </p>
    </div>
  </section>
</template>
