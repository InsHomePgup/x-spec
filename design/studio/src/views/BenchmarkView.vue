<script setup lang="ts">
import type { BenchmarkProgress, BenchmarkResult } from '@speclens/contracts'
import { Play, RotateCcw } from 'lucide-vue-next'
import ScoreComparisonList from '../components/benchmark/ScoreComparisonList.vue'
import WorkloadRatingsGrid from '../components/benchmark/WorkloadRatingsGrid.vue'

defineProps<{
  result: BenchmarkResult | null
  progress: BenchmarkProgress
}>()

const emit = defineEmits<{
  run: []
}>()
</script>

<template>
  <div class="mx-auto flex max-w-[1040px] flex-col gap-3.5">
    <section class="sl-card flex flex-wrap items-center justify-between gap-4 px-5 py-4">
      <div class="flex items-center gap-4">
        <div
          class="flex h-16 w-16 shrink-0 flex-col items-center justify-center rounded-2xl border"
          style="background: var(--sl-accent-soft); border-color: var(--sl-accent-border)"
        >
          <span class="font-mono-num text-[26px] font-semibold leading-none" style="color: var(--sl-accent)">
            {{ result?.compositeScore ?? '--' }}
          </span>
          <span class="mt-1 text-[10px]" style="color: var(--sl-text-muted)">综合分</span>
        </div>
        <div>
          <h2 class="text-[15px] font-semibold tracking-tight" style="color: var(--sl-text)">
            30 秒轻量快速跑分
          </h2>
          <p class="mt-0.5 text-[12px]" style="color: var(--sl-text-secondary)">
            {{ result?.positioningLabel ?? '点击开始测试以获取整机定位与场景评级' }}
          </p>
          <p v-if="result" class="mt-0.5 text-[11px] tabular-nums" style="color: var(--sl-text-muted)">
            最近完成：{{ result.completedAt }} · 用时约 {{ result.durationSec }}s（Mock 演示为快速播放）
          </p>
        </div>
      </div>

      <button
        type="button"
        :disabled="progress.running"
        class="inline-flex h-9 shrink-0 cursor-pointer items-center gap-1.5 rounded-lg px-4 text-[12.5px] font-medium text-white transition-opacity disabled:opacity-60"
        style="background: var(--sl-accent)"
        @click="emit('run')"
      >
        <RotateCcw v-if="result && !progress.running" class="h-3.5 w-3.5" />
        <Play v-else class="h-3.5 w-3.5" />
        <span>{{ progress.running ? '测试进行中…' : result ? '重新跑分' : '开始快速跑分' }}</span>
      </button>
    </section>

    <section v-if="progress.running" class="sl-card px-5 py-4">
      <div class="flex items-center justify-between text-[12px]">
        <span class="font-medium" style="color: var(--sl-text)">
          阶段 {{ progress.stageIndex }}/{{ progress.totalStages }}：{{ progress.stageLabel }}
        </span>
        <span class="font-mono-num font-semibold" style="color: var(--sl-accent)">{{ progress.percent }}%</span>
      </div>
      <div class="mt-2.5 h-2 w-full overflow-hidden rounded-full" style="background: var(--sl-surface-muted)">
        <div
          class="h-full rounded-full transition-all duration-200"
          :style="{ width: `${progress.percent}%`, background: 'var(--sl-accent)' }"
        />
      </div>
    </section>

    <template v-if="result">
      <div class="px-0.5 text-[12px] font-semibold" style="color: var(--sl-text-secondary)">
        分项物理指标与参考对比
      </div>
      <ScoreComparisonList :sub-scores="result.subScores" />

      <div class="mt-1 px-0.5 text-[12px] font-semibold" style="color: var(--sl-text-secondary)">
        实际场景胜任度评级
      </div>
      <WorkloadRatingsGrid :workloads="result.workloads" />
    </template>
  </div>
</template>
