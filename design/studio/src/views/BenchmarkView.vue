<script setup lang="ts">
import {
  formatBattleReport,
  type BenchmarkProgress,
  type BenchmarkResult,
  type HardwareProfile,
} from '@x-spec/contracts'
import { Calculator, Check, Copy, Play, RotateCcw } from 'lucide-vue-next'
import { computed, ref } from 'vue'
import ScoreComparisonList from '../components/benchmark/ScoreComparisonList.vue'
import ScoreFormulaModal from '../components/benchmark/ScoreFormulaModal.vue'
import WorkloadRatingsGrid from '../components/benchmark/WorkloadRatingsGrid.vue'

const props = defineProps<{
  profile: HardwareProfile
  result: BenchmarkResult | null
  progress: BenchmarkProgress
}>()

const emit = defineEmits<{
  run: []
  toast: [message: string]
}>()

const formulaOpen = ref(false)
const copied = ref(false)

const tierStyle = computed(() => {
  const tier = props.result?.tier
  if (tier === 'S+' || tier === 'S') {
    return { bg: 'var(--xs-accent-soft)', border: 'var(--xs-accent-border)', color: 'var(--xs-accent)' }
  }
  if (tier === 'A+' || tier === 'A') {
    return { bg: 'var(--xs-emerald-soft)', border: 'var(--xs-emerald-border)', color: 'var(--xs-emerald)' }
  }
  return { bg: 'var(--xs-amber-soft)', border: 'var(--xs-amber-border)', color: 'var(--xs-amber)' }
})

async function copyBattleReport() {
  if (!props.result) return
  try {
    await navigator.clipboard.writeText(formatBattleReport(props.profile, props.result))
    copied.value = true
    emit('toast', '战绩已复制，可直接发给朋友对比')
    window.setTimeout(() => {
      copied.value = false
    }, 1800)
  } catch {
    emit('toast', '剪贴板写入失败')
  }
}
</script>

<template>
  <div class="mx-auto flex max-w-[1040px] flex-col gap-3">
    <section class="xs-card px-5 py-4">
      <div class="flex flex-nowrap items-center justify-between gap-4">
        <div class="flex min-w-0 items-center gap-4">
          <div
            class="flex h-16 min-w-[116px] shrink-0 flex-col items-center justify-center rounded-2xl border px-3"
            style="background: var(--xs-accent-soft); border-color: var(--xs-accent-border)"
          >
            <span class="font-mono-num text-[24px] font-semibold leading-none tracking-tight" style="color: var(--xs-accent)">
              {{ result ? result.totalScore.toLocaleString('en-US') : '--' }}
            </span>
            <span class="mt-1 font-mono-num text-[10px]" style="color: var(--xs-text-muted)">
              {{ result?.algorithmVersion ?? 'X-Score v1' }}
            </span>
          </div>
          <div class="min-w-0">
            <div class="flex items-center gap-2">
              <h2 class="text-[15px] font-semibold tracking-tight" style="color: var(--xs-text)">
                30 秒轻量快速跑分
              </h2>
              <span
                v-if="result"
                class="rounded-md border px-2 py-0.5 font-mono-num text-[11px] font-semibold"
                :style="{ background: tierStyle.bg, borderColor: tierStyle.border, color: tierStyle.color }"
              >
                {{ result.tier }} · {{ result.tierLabel }}
              </span>
            </div>
            <p class="mt-0.5 truncate text-[12px]" style="color: var(--xs-text-secondary)">
              {{ result?.positioningLabel ?? '点击开始测试以获取总分、段位与场景评级' }}
            </p>
            <p v-if="result && !progress.running" class="mt-0.5 text-[11px] tabular-nums" style="color: var(--xs-text-muted)">
              基准线 10,000（i5-13400 + RTX 4060）· 算术 {{ result.arithmeticScore.toLocaleString('en-US') }} / 几何 {{ result.geometricScore.toLocaleString('en-US') }}
            </p>
            <p v-else-if="progress.running" class="mt-0.5 text-[11px] tabular-nums" style="color: var(--xs-accent)">
              阶段 {{ progress.stageIndex }}/{{ progress.totalStages }}：{{ progress.stageLabel }}（{{ progress.percent }}%）
            </p>
          </div>
        </div>

        <div class="flex shrink-0 items-center gap-2">
          <button
            type="button"
            class="inline-flex h-9 cursor-pointer items-center gap-1 rounded-lg border px-2.5 text-[12px] font-medium transition-colors"
            style="background: var(--xs-surface); border-color: var(--xs-border); color: var(--xs-text-secondary)"
            @click="formulaOpen = true"
          >
            <Calculator class="h-3.5 w-3.5" />
            <span>算法</span>
          </button>
          <button
            v-if="result"
            type="button"
            class="inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-lg border px-3 text-[12px] font-medium transition-colors"
            style="background: var(--xs-surface); border-color: var(--xs-border); color: var(--xs-text)"
            @click="copyBattleReport"
          >
            <Check v-if="copied" class="h-3.5 w-3.5" style="color: var(--xs-emerald)" />
            <Copy v-else class="h-3.5 w-3.5" />
            <span>{{ copied ? '已复制' : '复制战绩' }}</span>
          </button>
          <button
            type="button"
            :disabled="progress.running"
            class="inline-flex h-9 cursor-pointer items-center gap-1.5 rounded-lg px-4 text-[12.5px] font-medium transition-opacity disabled:opacity-60"
            style="background: var(--xs-accent); color: var(--xs-on-accent, #ffffff)"
            @click="emit('run')"
          >
            <RotateCcw v-if="result && !progress.running" class="h-3.5 w-3.5" />
            <Play v-else class="h-3.5 w-3.5" />
            <span>{{ progress.running ? '测试中…' : result ? '重新跑分' : '开始跑分' }}</span>
          </button>
        </div>
      </div>

      <div v-if="progress.running" class="mt-3 h-1.5 w-full overflow-hidden rounded-full" style="background: var(--xs-surface-muted)">
        <div
          class="h-full rounded-full transition-all duration-200"
          :style="{ width: `${progress.percent}%`, background: 'var(--xs-accent)' }"
        />
      </div>
    </section>

    <template v-if="result">
      <div class="px-0.5 text-[12px] font-semibold" style="color: var(--xs-text-secondary)">
        分项得分、权重与物理指标
      </div>
      <ScoreComparisonList :sub-scores="result.subScores" />

      <div class="px-0.5 text-[12px] font-semibold" style="color: var(--xs-text-secondary)">
        实际场景胜任度评级
      </div>
      <WorkloadRatingsGrid :workloads="result.workloads" />
    </template>

    <ScoreFormulaModal :open="formulaOpen" :result="result" @close="formulaOpen = false" />
  </div>
</template>
