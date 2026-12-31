<script setup lang="ts">
import type {
  HardwareProfile,
  SensorAccessMode,
  StressTestSnapshot,
  VitalsSample,
} from '@speclens/contracts'
import { ShieldCheck, ShieldOff } from 'lucide-vue-next'
import MetricSparklineCard from '../components/vitals/MetricSparklineCard.vue'
import QuickStressCard from '../components/vitals/QuickStressCard.vue'

defineProps<{
  profile: HardwareProfile
  sensorMode: SensorAccessMode
  history: VitalsSample[]
  latest: VitalsSample | null
  stressSnapshot: StressTestSnapshot
}>()

const emit = defineEmits<{
  'update:sensor': [mode: SensorAccessMode]
  'start-stress': []
  'stop-stress': []
}>()
</script>

<template>
  <div class="mx-auto flex max-w-[1040px] flex-col gap-3.5">
    <section class="sl-card flex flex-wrap items-center justify-between gap-3 px-4 py-3 text-[12px]">
      <div class="flex items-center gap-2.5">
        <ShieldCheck v-if="sensorMode === 'deep'" class="h-4 w-4 shrink-0" style="color: var(--sl-emerald)" />
        <ShieldOff v-else class="h-4 w-4 shrink-0" style="color: var(--sl-amber)" />
        <div>
          <p class="font-medium" style="color: var(--sl-text)">
            {{ sensorMode === 'deep' ? '深度传感已启用（模拟 PawnIO 签名驱动）' : '基础无驱动模式（部分温度与功耗不可读）' }}
          </p>
          <p class="text-[11px]" style="color: var(--sl-text-muted)">
            {{
              sensorMode === 'deep'
                ? '可读取 CPU/GPU 温度、封装功耗与风扇转速；SpecLens 绝不捆绑报毒驱动 WinRing0。'
                : '默认不安装驱动、不触发杀软拦截；点击右侧可预览深度传感界面状态。'
            }}
          </p>
        </div>
      </div>

      <button
        type="button"
        class="cursor-pointer rounded-lg border px-2.5 py-1.5 text-[11.5px] font-medium transition-colors"
        style="background: var(--sl-surface-muted); border-color: var(--sl-border); color: var(--sl-text)"
        @click="emit('update:sensor', sensorMode === 'deep' ? 'basic' : 'deep')"
      >
        {{ sensorMode === 'deep' ? '预览基础无驱动模式' : '切换深度传感预览' }}
      </button>
    </section>

    <section class="grid grid-cols-1 gap-3 md:grid-cols-2 lg:grid-cols-3">
      <MetricSparklineCard
        title="CPU 温度"
        :subtitle="profile.cpu.model"
        :value-label="latest?.cpuTempC != null ? String(latest.cpuTempC) : '--'"
        unit="°C"
        :values="history.map((s) => s.cpuTempC)"
        :min="30"
        :max="100"
        color-var="var(--sl-amber)"
        :unavailable-reason="sensorMode === 'basic' ? '需深度传感' : null"
        :meta-left="`主频 ${latest?.cpuClockGhz.toFixed(2) ?? '--'} GHz`"
        :meta-right="latest?.cpuPowerW != null ? `功耗 ${latest.cpuPowerW} W` : '功耗不可读'"
      />

      <MetricSparklineCard
        title="CPU 占用率"
        :subtitle="`${profile.cpu.physicalCores} 核 ${profile.cpu.logicalThreads} 线程`"
        :value-label="String(latest?.cpuUsagePct ?? 0)"
        unit="%"
        :values="history.map((s) => s.cpuUsagePct)"
        :min="0"
        :max="100"
        color-var="var(--sl-accent)"
        :meta-left="`频率 ${latest?.cpuClockGhz.toFixed(2) ?? '--'} GHz`"
        :meta-right="latest?.fanRpm != null ? `风扇 ${latest.fanRpm} RPM` : '风扇需深度传感'"
      />

      <MetricSparklineCard
        title="GPU 温度与负载"
        :subtitle="profile.gpus[0].model"
        :value-label="latest?.gpuTempC != null ? String(latest.gpuTempC) : '--'"
        unit="°C"
        :values="history.map((s) => s.gpuTempC)"
        :min="25"
        :max="95"
        color-var="var(--sl-emerald)"
        :unavailable-reason="latest?.gpuTempC == null ? '需深度传感' : null"
        :meta-left="`负载 ${latest?.gpuUsagePct ?? 0}%`"
        :meta-right="latest?.gpuPowerW != null ? `功耗 ${latest.gpuPowerW} W` : '核显共享功耗'"
      />
    </section>

    <section class="sl-card flex flex-wrap items-center justify-between gap-4 px-4 py-3 text-[12px] tabular-nums">
      <div class="flex items-center gap-3">
        <span class="font-medium" style="color: var(--sl-text)">当前内存占用</span>
        <span class="font-mono-num" style="color: var(--sl-text-secondary)">
          {{ latest?.memoryUsedGb.toFixed(1) ?? '--' }} / {{ profile.memory.totalGb }} GB（{{ latest?.memoryUsagePct ?? 0 }}%）
        </span>
      </div>
      <div class="h-1.5 w-full overflow-hidden rounded-full sm:w-64" style="background: var(--sl-surface-muted)">
        <div
          class="h-full rounded-full transition-all duration-500"
          :style="{ width: `${latest?.memoryUsagePct ?? 0}%`, background: 'var(--sl-accent)' }"
        />
      </div>
    </section>

    <QuickStressCard
      :snapshot="stressSnapshot"
      @start="emit('start-stress')"
      @stop="emit('stop-stress')"
    />
  </div>
</template>
