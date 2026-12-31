<script setup lang="ts">
import {
  XSCORE_TIERS,
  XSCORE_WEIGHTS,
  type BenchmarkResult,
  type BenchmarkStageKey,
} from '@x-spec/contracts'
import { X } from 'lucide-vue-next'

defineProps<{
  open: boolean
  result: BenchmarkResult | null
}>()

const emit = defineEmits<{
  close: []
}>()

const WEIGHT_ROWS: { key: BenchmarkStageKey; label: string; baseline: string }[] = [
  { key: 'gpu', label: 'GPU 计算', baseline: 'RTX 4060 = 10,000' },
  { key: 'cpu-multi', label: 'CPU 多核', baseline: 'i5-13400 = 10,000' },
  { key: 'cpu-single', label: 'CPU 单核', baseline: 'i5-13400 = 10,000' },
  { key: 'storage', label: '系统盘 (40%顺序+60%4K)', baseline: '主流 PCIe 4.0 = 10,000' },
  { key: 'memory', label: '内存 (带宽+延迟)', baseline: 'DDR5-5200 双通道 = 10,000' },
]
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4 backdrop-blur-[2px]"
      @click.self="emit('close')"
    >
      <div
        class="flex w-full max-w-[540px] flex-col overflow-hidden rounded-2xl border shadow-2xl"
        style="background: var(--xs-surface); border-color: var(--xs-border)"
      >
        <div
          class="flex items-center justify-between border-b px-5 py-3.5"
          style="border-color: var(--xs-border)"
        >
          <div>
            <h3 class="text-[14px] font-semibold" style="color: var(--xs-text)">X-Score v1 算法说明</h3>
            <p class="text-[11.5px]" style="color: var(--xs-text-muted)">公开透明、无上限、防偏科的综合跑分公式</p>
          </div>
          <button
            type="button"
            class="cursor-pointer rounded-lg p-1.5 transition-colors hover:opacity-75"
            style="color: var(--xs-text-muted)"
            @click="emit('close')"
          >
            <X class="h-4 w-4" />
          </button>
        </div>

        <div class="space-y-4 p-5 text-[12px]">
          <div class="rounded-xl border p-3.5" style="background: var(--xs-bg); border-color: var(--xs-border)">
            <p class="font-mono-num text-[12px] font-semibold" style="color: var(--xs-accent)">
              X-Score = round(0.7 × 加权算术均值 + 0.3 × 加权几何均值)
            </p>
            <p class="mt-1.5 text-[11.5px]" style="color: var(--xs-text-secondary)">
              主流台式机基准线锚定 <strong>10,000</strong> 分（不设封顶）。30% 几何平均会温和惩罚明显短板（如单通道内存或慢盘）。
            </p>
            <div v-if="result" class="mt-2.5 flex flex-wrap gap-x-4 gap-y-1 border-t pt-2 font-mono-num text-[11px]" style="border-color: var(--xs-border-subtle); color: var(--xs-text-muted)">
              <span>本次算术 {{ result.arithmeticScore.toLocaleString('en-US') }}</span>
              <span>几何 {{ result.geometricScore.toLocaleString('en-US') }}</span>
              <span class="font-semibold" style="color: var(--xs-text)">总分 {{ result.totalScore.toLocaleString('en-US') }}</span>
            </div>
          </div>

          <div>
            <p class="mb-2 text-[11.5px] font-semibold" style="color: var(--xs-text-secondary)">子项权重与 10,000 分基准</p>
            <div class="divide-y rounded-xl border" style="border-color: var(--xs-border)">
              <div
                v-for="row in WEIGHT_ROWS"
                :key="row.key"
                class="flex items-center justify-between px-3 py-2 text-[11.5px]"
                style="border-color: var(--xs-border-subtle)"
              >
                <span style="color: var(--xs-text)">{{ row.label }}</span>
                <div class="flex items-center gap-3">
                  <span style="color: var(--xs-text-muted)">{{ row.baseline }}</span>
                  <span class="w-9 text-right font-mono-num font-semibold" style="color: var(--xs-accent)">
                    {{ Math.round(XSCORE_WEIGHTS[row.key] * 100) }}%
                  </span>
                </div>
              </div>
            </div>
          </div>

          <div>
            <p class="mb-2 text-[11.5px] font-semibold" style="color: var(--xs-text-secondary)">段位区间</p>
            <div class="grid grid-cols-4 gap-2 text-[11px]">
              <div
                v-for="t in XSCORE_TIERS"
                :key="t.tier"
                class="rounded-lg border px-2 py-1.5"
                style="background: var(--xs-bg); border-color: var(--xs-border-subtle)"
              >
                <div class="flex items-center justify-between font-mono-num">
                  <span class="font-semibold" style="color: var(--xs-text)">{{ t.tier }}</span>
                  <span class="text-[10px]" style="color: var(--xs-text-muted)">{{ t.minScore > 0 ? `≥${(t.minScore / 1000).toFixed(t.minScore % 1000 === 0 ? 0 : 1)}k` : '<3.8k' }}</span>
                </div>
                <p class="mt-0.5 text-[10.5px]" style="color: var(--xs-text-secondary)">{{ t.label }}</p>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  </Teleport>
</template>
