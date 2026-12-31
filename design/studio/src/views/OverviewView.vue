<script setup lang="ts">
import type { HardwareProfile } from '@x-spec/contracts'
import { ArrowRight, Gauge } from 'lucide-vue-next'
import DeviceAdaptiveCards from '../components/overview/DeviceAdaptiveCards.vue'
import HardwareBentoGrid from '../components/overview/HardwareBentoGrid.vue'
import MachineHeroBanner from '../components/overview/MachineHeroBanner.vue'

defineProps<{
  profile: HardwareProfile
  scanning: boolean
  compositeScore: number | null
}>()

const emit = defineEmits<{
  rescan: []
  toast: [message: string]
  'open-details': [category: string]
  'open-benchmark': []
}>()
</script>

<template>
  <div class="mx-auto flex max-w-[1040px] flex-col gap-3.5">
    <MachineHeroBanner
      :profile="profile"
      :scanning="scanning"
      @rescan="emit('rescan')"
      @toast="emit('toast', $event)"
    />

    <HardwareBentoGrid :profile="profile" @inspect-category="emit('open-details', $event)" />

    <DeviceAdaptiveCards :profile="profile" @inspect-category="emit('open-details', $event)" />

    <section class="xs-card flex flex-wrap items-center justify-between gap-3 px-4 py-3">
      <div class="flex items-center gap-3">
        <div
          class="flex h-8 w-8 shrink-0 items-center justify-center rounded-lg"
          style="background: var(--xs-accent-soft); color: var(--xs-accent)"
        >
          <Gauge class="h-4 w-4" />
        </div>
        <div>
          <p class="text-[12.5px] font-medium" style="color: var(--xs-text)">
            快速评估整机水平
            <span v-if="compositeScore !== null" class="ml-2 font-mono-num font-semibold" style="color: var(--xs-accent)">
              当前基准 {{ compositeScore }} 分
            </span>
          </p>
          <p class="text-[11.5px]" style="color: var(--xs-text-muted)">
            约 30 秒完成 CPU、内存带宽、硬盘 4K 与基础 GPU 计算测试，给出直观场景评级。
          </p>
        </div>
      </div>
      <button
        type="button"
        class="inline-flex cursor-pointer items-center gap-1.5 rounded-lg px-3 py-1.5 text-[12px] font-medium text-white transition-opacity hover:opacity-90"
        style="background: var(--xs-accent)"
        @click="emit('open-benchmark')"
      >
        <span>前往快速跑分</span>
        <ArrowRight class="h-3.5 w-3.5" />
      </button>
    </section>
  </div>
</template>
