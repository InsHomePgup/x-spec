<script setup lang="ts">
import type { BenchmarkResult, HardwareProfile, HealthSummary } from '@speclens/contracts'
import { toPng } from 'html-to-image'
import { Check, Copy, Download, X } from 'lucide-vue-next'
import { computed, ref } from 'vue'

const props = defineProps<{
  open: boolean
  profile: HardwareProfile
  health: HealthSummary
  benchmark: BenchmarkResult | null
  markdown: string
}>()

const emit = defineEmits<{
  close: []
  toast: [message: string]
}>()

const cardDark = ref(true)
const includeBenchmark = ref(true)
const includeIssues = ref(true)
const exporting = ref(false)
const copiedMd = ref(false)
const cardRef = ref<HTMLElement | null>(null)

const primaryGpu = computed(() => props.profile.gpus.find((g) => g.isPrimaryDisplay) ?? props.profile.gpus[0])
const primaryDisp = computed(() => props.profile.displays.find((d) => d.isPrimary) ?? props.profile.displays[0])
const systemDrive = computed(() => props.profile.storage.find((s) => s.isSystemDrive) ?? props.profile.storage[0])

async function downloadPng() {
  if (!cardRef.value || exporting.value) return
  exporting.value = true
  try {
    const dataUrl = await toPng(cardRef.value, { pixelRatio: 2, cacheBust: true })
    const link = document.createElement('a')
    link.download = `SpecLens-${props.profile.id}.png`
    link.href = dataUrl
    link.click()
    emit('toast', '配置卡片 PNG 已导出')
  } catch {
    emit('toast', 'PNG 导出失败，请重试')
  } finally {
    exporting.value = false
  }
}

async function copyMarkdown() {
  try {
    await navigator.clipboard.writeText(props.markdown)
    copiedMd.value = true
    emit('toast', '已复制 Markdown 报告到剪贴板')
    window.setTimeout(() => {
      copiedMd.value = false
    }, 1800)
  } catch {
    emit('toast', '剪贴板写入失败')
  }
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4 backdrop-blur-[2px]"
      @click.self="emit('close')"
    >
      <div
        class="flex w-full max-w-[660px] flex-col overflow-hidden rounded-2xl border shadow-2xl"
        style="background: var(--sl-surface); border-color: var(--sl-border)"
      >
        <div
          class="flex items-center justify-between border-b px-5 py-3.5"
          style="border-color: var(--sl-border)"
        >
          <div>
            <h3 class="text-[14px] font-semibold" style="color: var(--sl-text)">导出配置名片</h3>
            <p class="text-[11.5px]" style="color: var(--sl-text-muted)">生成极简硬件参数图，方便留档、验机或发给他人查看</p>
          </div>
          <button
            type="button"
            class="cursor-pointer rounded-lg p-1.5 transition-colors hover:opacity-75"
            style="color: var(--sl-text-muted)"
            @click="emit('close')"
          >
            <X class="h-4 w-4" />
          </button>
        </div>

        <div class="flex flex-wrap items-center gap-4 border-b px-5 py-2.5 text-[12px]" style="border-color: var(--sl-border-subtle); color: var(--sl-text-secondary)">
          <label class="inline-flex cursor-pointer items-center gap-1.5">
            <input v-model="cardDark" type="checkbox" class="accent-indigo-600" />
            <span>深色卡片</span>
          </label>
          <label class="inline-flex cursor-pointer items-center gap-1.5">
            <input v-model="includeBenchmark" type="checkbox" class="accent-indigo-600" />
            <span>包含跑分</span>
          </label>
          <label class="inline-flex cursor-pointer items-center gap-1.5">
            <input v-model="includeIssues" type="checkbox" class="accent-indigo-600" />
            <span>包含体检提示</span>
          </label>
        </div>

        <div class="flex justify-center p-5" style="background: var(--sl-bg)">
          <div
            ref="cardRef"
            class="w-full max-w-[540px] rounded-xl border p-5"
            :style="
              cardDark
                ? { background: '#0F1218', borderColor: '#252B37', color: '#F3F5F8' }
                : { background: '#FFFFFF', borderColor: '#E4E7EC', color: '#101828' }
            "
          >
            <div class="flex items-start justify-between gap-4">
              <div>
                <div class="flex items-center gap-2">
                  <span class="inline-block h-2 w-2 rounded-full" style="background: #6366f1" />
                  <span class="text-[11px] font-medium opacity-60">SpecLens Hardware Card</span>
                </div>
                <h4 class="mt-1.5 text-[17px] font-semibold tracking-tight">{{ profile.displayName }}</h4>
                <p class="mt-0.5 text-[11.5px] opacity-65">{{ profile.os.name }} {{ profile.os.edition }} · {{ profile.collectedAt }}</p>
              </div>
              <div class="text-right">
                <div class="font-mono-num text-[24px] font-semibold leading-none" style="color: #818cf8">{{ health.score }}</div>
                <div class="mt-1 text-[10px] opacity-60">健康分</div>
              </div>
            </div>

            <div class="mt-4 grid grid-cols-2 gap-x-5 gap-y-2.5 border-y py-3.5 text-[11.5px]" :style="{ borderColor: cardDark ? '#222834' : '#EEF0F4' }">
              <div><span class="opacity-55">CPU</span><p class="mt-0.5 font-medium">{{ profile.cpu.model }}</p></div>
              <div><span class="opacity-55">显卡</span><p class="mt-0.5 font-medium">{{ primaryGpu.model }}</p></div>
              <div><span class="opacity-55">内存</span><p class="mt-0.5 font-medium tabular-nums">{{ profile.memory.totalGb }}GB {{ profile.memory.type }}-{{ profile.memory.currentSpeedMt }} · {{ profile.memory.channelMode === 'dual' ? '双通道' : '单通道' }}</p></div>
              <div><span class="opacity-55">硬盘</span><p class="mt-0.5 font-medium tabular-nums">{{ systemDrive.model }} ({{ systemDrive.healthPercent }}%)</p></div>
              <div><span class="opacity-55">屏幕</span><p class="mt-0.5 font-medium tabular-nums">{{ primaryDisp.resolution }} @ {{ primaryDisp.currentRefreshHz }}Hz</p></div>
              <div>
                <span class="opacity-55">{{ profile.battery?.present ? '电池' : '主板' }}</span>
                <p class="mt-0.5 font-medium tabular-nums">
                  {{ profile.battery?.present ? `健康 ${profile.battery.healthPercent}% · ${profile.battery.cycleCount} 循环` : profile.motherboard.model }}
                </p>
              </div>
            </div>

            <div v-if="includeBenchmark && benchmark" class="mt-3 flex items-center justify-between text-[11.5px] tabular-nums">
              <span class="opacity-65">快速跑分综合得分</span>
              <span class="font-mono-num font-semibold" style="color: #818cf8">{{ benchmark.compositeScore }} 分 · {{ benchmark.positioningLabel.split(' · ')[0] }}</span>
            </div>

            <div v-if="includeIssues && health.issues.length > 0" class="mt-2.5 flex flex-wrap gap-1.5">
              <span
                v-for="issue in health.issues"
                :key="issue.id"
                class="rounded px-1.5 py-0.5 text-[10px]"
                :style="
                  cardDark
                    ? { background: 'rgba(245,158,11,0.14)', color: '#FBBF24' }
                    : { background: '#FFFBEB', color: '#B45309' }
                "
              >
                {{ issue.title }}
              </span>
            </div>
          </div>
        </div>

        <div class="flex items-center justify-end gap-2 border-t px-5 py-3" style="border-color: var(--sl-border)">
          <button
            type="button"
            class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg border px-3 py-1.5 text-[12px] font-medium"
            style="background: var(--sl-surface); border-color: var(--sl-border); color: var(--sl-text)"
            @click="copyMarkdown"
          >
            <Check v-if="copiedMd" class="h-3.5 w-3.5" style="color: var(--sl-emerald)" />
            <Copy v-else class="h-3.5 w-3.5" />
            <span>{{ copiedMd ? '已复制' : '复制 Markdown' }}</span>
          </button>
          <button
            type="button"
            :disabled="exporting"
            class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3.5 py-1.5 text-[12px] font-medium text-white disabled:opacity-60"
            style="background: var(--sl-accent)"
            @click="downloadPng"
          >
            <Download class="h-3.5 w-3.5" />
            <span>{{ exporting ? '导出中…' : '下载 PNG' }}</span>
          </button>
        </div>
      </div>
    </div>
  </Teleport>
</template>
