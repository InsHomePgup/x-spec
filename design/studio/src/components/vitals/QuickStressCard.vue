<script setup lang="ts">
import type { StressTestSnapshot } from '@x-spec/contracts'
import { AlertTriangle, CheckCircle2, Flame, Square } from 'lucide-vue-next'
import { computed } from 'vue'

const props = defineProps<{
  snapshot: StressTestSnapshot
}>()

const emit = defineEmits<{
  start: []
  stop: []
}>()

const progressPct = computed(() =>
  props.snapshot.durationSec > 0
    ? Math.min(100, Math.round((props.snapshot.elapsedSec / props.snapshot.durationSec) * 100))
    : 0,
)

const verdictStyle = computed(() => {
  if (props.snapshot.verdict === 'throttled') {
    return {
      bg: 'var(--xs-amber-soft)',
      border: 'var(--xs-amber-border)',
      color: 'var(--xs-amber)',
      icon: AlertTriangle,
    }
  }
  if (props.snapshot.verdict === 'healthy') {
    return {
      bg: 'var(--xs-emerald-soft)',
      border: 'var(--xs-emerald-border)',
      color: 'var(--xs-emerald)',
      icon: CheckCircle2,
    }
  }
  return {
    bg: 'var(--xs-surface-muted)',
    border: 'var(--xs-border)',
    color: 'var(--xs-text-secondary)',
    icon: Flame,
  }
})
</script>

<template>
  <section class="xs-card flex flex-col gap-3 p-4">
    <div class="flex flex-wrap items-center justify-between gap-3">
      <div>
        <h3 class="text-[14px] font-semibold" style="color: var(--xs-text)">极速散热压测（30 秒）</h3>
        <p class="mt-0.5 text-[12px]" style="color: var(--xs-text-muted)">
          观察台式机或笔记本在高负载下的峰值温度与持续主频，不做长时间极限烤机。
        </p>
      </div>
      <button
        v-if="!snapshot.running"
        type="button"
        class="inline-flex h-9 shrink-0 cursor-pointer items-center gap-1.5 rounded-lg px-4 text-[12.5px] font-medium transition-opacity hover:opacity-90"
        style="background: var(--xs-accent); color: var(--xs-on-accent, #ffffff)"
        @click="emit('start')"
      >
        <Flame class="h-3.5 w-3.5" />
        <span>{{ snapshot.elapsedSec >= snapshot.durationSec ? '重新压测' : '开始 30s 压测' }}</span>
      </button>
      <button
        v-else
        type="button"
        class="inline-flex h-9 shrink-0 cursor-pointer items-center gap-1.5 rounded-lg border px-4 text-[12.5px] font-medium transition-colors"
        style="background: var(--xs-rose-soft); border-color: var(--xs-rose-border); color: var(--xs-rose)"
        @click="emit('stop')"
      >
        <Square class="h-3.5 w-3.5" />
        <span class="tabular-nums">停止（{{ snapshot.elapsedSec }}/{{ snapshot.durationSec }}s）</span>
      </button>
    </div>

    <div v-if="snapshot.running || snapshot.elapsedSec > 0" class="h-1.5 w-full overflow-hidden rounded-full" style="background: var(--xs-surface-muted)">
      <div
        class="h-full rounded-full transition-all duration-300"
        :style="{
          width: `${progressPct}%`,
          background: snapshot.verdict === 'throttled' ? 'var(--xs-amber)' : snapshot.verdict === 'healthy' ? 'var(--xs-emerald)' : 'var(--xs-accent)',
        }"
      />
    </div>

    <div
      class="flex flex-row items-center justify-between gap-3 rounded-xl border p-3"
      :style="{ background: verdictStyle.bg, borderColor: verdictStyle.border }"
    >
      <div class="flex items-start gap-2.5">
        <component :is="verdictStyle.icon" class="mt-0.5 h-4 w-4 shrink-0" :style="{ color: verdictStyle.color }" />
        <div>
          <p class="text-[12.5px] font-semibold" :style="{ color: verdictStyle.color }">{{ snapshot.verdictTitle }}</p>
          <p class="mt-0.5 text-[11.5px]" style="color: var(--xs-text-secondary)">{{ snapshot.verdictDetail }}</p>
        </div>
      </div>

      <div v-if="snapshot.elapsedSec > 0" class="flex shrink-0 items-center gap-4 text-[11.5px] tabular-nums">
        <div>
          <span class="block text-[10.5px]" style="color: var(--xs-text-muted)">CPU 峰值</span>
          <span class="font-mono-num font-semibold" style="color: var(--xs-text)">
            {{ snapshot.peakCpuTempC !== null ? `${snapshot.peakCpuTempC}°C` : '需深度传感' }}
          </span>
        </div>
        <div>
          <span class="block text-[10.5px]" style="color: var(--xs-text-muted)">持续最低主频</span>
          <span class="font-mono-num font-semibold" style="color: var(--xs-text)">
            {{ snapshot.minSustainedClockGhz !== null ? `${snapshot.minSustainedClockGhz.toFixed(2)} GHz` : '--' }}
          </span>
        </div>
      </div>
    </div>
  </section>
</template>
