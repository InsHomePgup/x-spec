<script setup lang="ts">
import type {
  HardwareProfile,
  StressTestSnapshot,
  VitalsSample,
} from '@x-spec/contracts'
import { ShieldCheck } from 'lucide-vue-next'
import MetricSparklineCard from '../components/vitals/MetricSparklineCard.vue'
import QuickStressCard from '../components/vitals/QuickStressCard.vue'

defineProps<{
  profile: HardwareProfile
  history: VitalsSample[]
  latest: VitalsSample | null
  stressSnapshot: StressTestSnapshot
}>()

const emit = defineEmits<{
  'start-stress': []
  'stop-stress': []
}>()
</script>

<template>
  <div class="mx-auto flex max-w-[1040px] flex-col gap-3">
    <section class="xs-card flex items-center justify-between gap-3 px-4 py-2 text-[11.5px]">
      <div class="flex min-w-0 items-center gap-2">
        <ShieldCheck class="h-3.5 w-3.5 shrink-0" style="color: var(--xs-emerald)" />
        <span class="truncate font-medium" style="color: var(--xs-text)">管理员权限已就绪</span>
        <span class="truncate" style="color: var(--xs-text-muted)">· 实时采样 1s · 硬件不支持的传感器自动显示 --</span>
      </div>
      <span class="shrink-0 font-mono-num text-[10.5px]" style="color: var(--xs-text-muted)">Zero WinRing0</span>
    </section>

    <section class="grid grid-cols-3 gap-3">
      <MetricSparklineCard
        title="CPU 温度"
        :subtitle="profile.cpu.model"
        :value-label="latest?.cpuTempC != null ? String(latest.cpuTempC) : '--'"
        unit="°C"
        :values="history.map((s) => s.cpuTempC)"
        :min="30"
        :max="100"
        color-var="var(--xs-amber)"
        :unavailable-reason="latest?.cpuTempC == null ? '传感器不可用' : null"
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
        color-var="var(--xs-accent)"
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
        color-var="var(--xs-emerald)"
        :unavailable-reason="latest?.gpuTempC == null ? '传感器不可用' : null"
        :meta-left="`负载 ${latest?.gpuUsagePct ?? 0}%`"
        :meta-right="latest?.gpuPowerW != null ? `功耗 ${latest.gpuPowerW} W` : '核显共享功耗'"
      />
    </section>

    <section class="xs-card flex flex-wrap items-center justify-between gap-4 px-4 py-2.5 text-[12px] tabular-nums">
      <div class="flex items-center gap-3">
        <span class="font-medium" style="color: var(--xs-text)">当前内存占用</span>
        <span class="font-mono-num" style="color: var(--xs-text-secondary)">
          {{ latest?.memoryUsedGb.toFixed(1) ?? '--' }} / {{ profile.memory.totalGb }} GB（{{ latest?.memoryUsagePct ?? 0 }}%）
        </span>
      </div>
      <div class="h-1.5 w-full overflow-hidden rounded-full sm:w-64" style="background: var(--xs-surface-muted)">
        <div
          class="h-full rounded-full transition-all duration-500"
          :style="{ width: `${latest?.memoryUsagePct ?? 0}%`, background: 'var(--xs-accent)' }"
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
