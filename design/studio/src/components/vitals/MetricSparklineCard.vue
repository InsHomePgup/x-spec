<script setup lang="ts">
import { Lock } from 'lucide-vue-next'
import { computed } from 'vue'

const props = defineProps<{
  title: string
  subtitle?: string
  valueLabel: string
  unit?: string
  values: (number | null)[]
  min: number
  max: number
  colorVar: string
  unavailableReason?: string | null
  metaLeft?: string
  metaRight?: string
}>()

const WIDTH = 280
const HEIGHT = 56

const validSeries = computed<number[]>(() =>
  props.values.filter((v): v is number => v !== null && Number.isFinite(v)),
)

const linePath = computed(() => {
  const arr = validSeries.value
  if (arr.length < 2) return ''
  const range = Math.max(1, props.max - props.min)
  return arr
    .map((val, idx) => {
      const x = (idx / (arr.length - 1)) * WIDTH
      const norm = Math.min(1, Math.max(0, (val - props.min) / range))
      const y = HEIGHT - norm * (HEIGHT - 8) - 4
      return `${idx === 0 ? 'M' : 'L'}${x.toFixed(1)},${y.toFixed(1)}`
    })
    .join(' ')
})

const areaPath = computed(() => {
  if (!linePath.value) return ''
  return `${linePath.value} L${WIDTH},${HEIGHT} L0,${HEIGHT} Z`
})

const gradientId = computed(() => `xs-grad-${props.title.replace(/\s+/g, '-')}`)
</script>

<template>
  <div class="xs-card flex min-w-0 flex-col justify-between p-3.5">
    <div class="flex items-start justify-between gap-2">
      <div class="min-w-0">
        <p class="truncate text-[12px] font-medium" style="color: var(--xs-text-muted)">{{ title }}</p>
        <p v-if="subtitle" class="mt-0.5 truncate text-[11px]" style="color: var(--xs-text-muted)">{{ subtitle }}</p>
      </div>
      <div class="shrink-0 text-right">
        <span
          v-if="!unavailableReason"
          class="inline-flex items-baseline font-mono-num text-[22px] font-semibold leading-none tracking-tight"
          style="color: var(--xs-text)"
        >
          {{ valueLabel }}<span v-if="unit" class="ml-0.5 text-[12px] font-medium" style="color: var(--xs-text-muted)">{{ unit }}</span>
        </span>
        <span
          v-else
          class="inline-flex items-center gap-1 rounded-md border px-2 py-0.5 text-[11px]"
          style="background: var(--xs-surface-muted); border-color: var(--xs-border); color: var(--xs-text-muted)"
        >
          <Lock class="h-3 w-3" />
          {{ unavailableReason }}
        </span>
      </div>
    </div>

    <div class="mt-2.5 h-[56px] w-full overflow-hidden rounded-lg" style="background: var(--xs-surface-muted)">
      <div
        v-if="unavailableReason"
        class="flex h-full items-center justify-center px-3 text-center text-[11px]"
        style="color: var(--xs-text-muted)"
      >
        当前为无驱动基础模式，授权深度传感后显示曲线
      </div>
      <svg v-else :viewBox="`0 0 ${WIDTH} ${HEIGHT}`" class="h-full w-full" preserveAspectRatio="none">
        <defs>
          <linearGradient :id="gradientId" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" :stop-color="colorVar" stop-opacity="0.22" />
            <stop offset="100%" :stop-color="colorVar" stop-opacity="0.01" />
          </linearGradient>
        </defs>
        <path :d="areaPath" :fill="`url(#${gradientId})`" />
        <path :d="linePath" fill="none" :stroke="colorVar" stroke-width="2" stroke-linejoin="round" stroke-linecap="round" />
      </svg>
    </div>

    <div
      v-if="metaLeft || metaRight"
      class="mt-2.5 flex items-center justify-between text-[11.5px] tabular-nums"
      style="color: var(--xs-text-muted)"
    >
      <span>{{ metaLeft }}</span>
      <span>{{ metaRight }}</span>
    </div>
  </div>
</template>
