<script setup lang="ts">
import type { HardwareProfile } from '@x-spec/contracts'
import {
  CircuitBoard,
  Cpu,
  HardDrive,
  MemoryStick,
  Monitor,
  TvMinimal,
} from 'lucide-vue-next'
import { computed } from 'vue'

const props = defineProps<{
  profile: HardwareProfile
}>()

const emit = defineEmits<{
  'inspect-category': [category: string]
}>()

const primaryGpu = computed(
  () => props.profile.gpus.find((g) => g.isPrimaryDisplay) ?? props.profile.gpus[0],
)
const extraGpuCount = computed(() => Math.max(0, props.profile.gpus.length - 1))
const primaryDisplay = computed(
  () => props.profile.displays.find((d) => d.isPrimary) ?? props.profile.displays[0],
)
const systemDrive = computed(
  () => props.profile.storage.find((s) => s.isSystemDrive) ?? props.profile.storage[0],
)
const extraDriveCount = computed(() => Math.max(0, props.profile.storage.length - 1))

function formatCapacity(gb: number): string {
  return gb >= 1000 ? `${(gb / 1000).toFixed(gb % 1000 === 0 ? 0 : 1)} TB` : `${gb} GB`
}
</script>

<template>
  <section class="grid grid-cols-1 gap-3 md:grid-cols-2 lg:grid-cols-3">
    <!-- CPU -->
    <button
      type="button"
      class="xs-card flex min-w-0 cursor-pointer flex-col justify-between p-3.5 text-left transition-colors hover:border-[var(--xs-accent-border)]"
      @click="emit('inspect-category', 'cpu')"
    >
      <div>
        <div class="flex items-center justify-between">
          <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--xs-text-muted)">
            <Cpu class="h-3.5 w-3.5" /> 处理器
          </span>
          <span class="font-mono-num text-[11px]" style="color: var(--xs-text-muted)">{{ profile.cpu.processNode }}</span>
        </div>
        <h2 class="mt-2 truncate text-[14px] font-semibold" style="color: var(--xs-text)">
          {{ profile.cpu.model }}
        </h2>
        <p class="mt-0.5 text-[12px] tabular-nums" style="color: var(--xs-text-secondary)">
          {{ profile.cpu.physicalCores }} 核 {{ profile.cpu.logicalThreads }} 线程 · {{ profile.cpu.coreLayout }}
        </p>
      </div>
      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px] tabular-nums" style="border-color: var(--xs-border-subtle); color: var(--xs-text-muted)">
        <span>{{ profile.cpu.baseClockGhz.toFixed(1) }} – {{ profile.cpu.boostClockGhz.toFixed(1) }} GHz</span>
        <span>L3 {{ profile.cpu.l3CacheMb }} MB</span>
      </div>
    </button>

    <!-- GPU -->
    <button
      type="button"
      class="xs-card flex min-w-0 cursor-pointer flex-col justify-between p-3.5 text-left transition-colors hover:border-[var(--xs-accent-border)]"
      @click="emit('inspect-category', 'gpu')"
    >
      <div>
        <div class="flex items-center justify-between">
          <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--xs-text-muted)">
            <TvMinimal class="h-3.5 w-3.5" /> 显卡
          </span>
          <span
            class="rounded px-1.5 py-0.5 text-[10px] font-medium"
            style="background: var(--xs-surface-muted); color: var(--xs-text-secondary)"
          >
            {{ primaryGpu.kind === 'discrete' ? '独显' : '核显' }}<template v-if="extraGpuCount > 0"> +{{ extraGpuCount }}</template>
          </span>
        </div>
        <h2 class="mt-2 truncate text-[14px] font-semibold" style="color: var(--xs-text)">
          {{ primaryGpu.model }}
        </h2>
        <p class="mt-0.5 text-[12px] tabular-nums" style="color: var(--xs-text-secondary)">
          {{ primaryGpu.kind === 'discrete' ? `${primaryGpu.vramGb} GB ${primaryGpu.vramType}` : primaryGpu.vramType }}
        </p>
      </div>
      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px] tabular-nums" style="border-color: var(--xs-border-subtle); color: var(--xs-text-muted)">
        <span>{{ primaryGpu.pcieCurrent }}</span>
        <span class="truncate pl-2">驱动 {{ primaryGpu.driverVersion.split(' ')[0] }}</span>
      </div>
    </button>

    <!-- Memory -->
    <button
      type="button"
      class="xs-card flex min-w-0 cursor-pointer flex-col justify-between p-3.5 text-left transition-colors hover:border-[var(--xs-accent-border)]"
      @click="emit('inspect-category', 'memory')"
    >
      <div>
        <div class="flex items-center justify-between">
          <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--xs-text-muted)">
            <MemoryStick class="h-3.5 w-3.5" /> 内存
          </span>
          <span
            class="rounded px-1.5 py-0.5 text-[10px] font-medium"
            style="background: var(--xs-surface-muted); color: var(--xs-text-secondary)"
          >
            {{ profile.memory.channelMode === 'dual' ? '双通道' : '单通道' }}
          </span>
        </div>
        <h2 class="mt-2 text-[14px] font-semibold tabular-nums" style="color: var(--xs-text)">
          {{ profile.memory.totalGb }} GB {{ profile.memory.type }}
        </h2>
        <p class="mt-0.5 text-[12px] tabular-nums" style="color: var(--xs-text-secondary)">
          {{ profile.memory.currentSpeedMt }} MT/s
          <template v-if="profile.memory.currentSpeedMt < profile.memory.ratedSpeedMt">
            （标称 {{ profile.memory.ratedSpeedMt }}）
          </template>
        </p>
      </div>
      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px]" style="border-color: var(--xs-border-subtle); color: var(--xs-text-muted)">
        <div class="flex items-center gap-1.5">
          <span
            v-for="mod in profile.memory.modules"
            :key="mod.slotLabel"
            :title="mod.occupied ? `${mod.slotLabel}: ${mod.capacityGb}GB` : `${mod.slotLabel}: 空槽`"
            class="h-2.5 w-5 rounded-[3px] border"
            :style="
              mod.occupied
                ? { background: 'var(--xs-accent)', borderColor: 'var(--xs-accent)' }
                : { background: 'transparent', borderColor: 'var(--xs-border)' }
            "
          />
        </div>
        <span class="tabular-nums">{{ profile.memory.slotsUsed }}/{{ profile.memory.slotsTotal }} {{ profile.memory.soldered ? '板载' : '插槽' }}</span>
      </div>
    </button>

    <!-- Storage -->
    <button
      type="button"
      class="xs-card flex min-w-0 cursor-pointer flex-col justify-between p-3.5 text-left transition-colors hover:border-[var(--xs-accent-border)]"
      @click="emit('inspect-category', 'storage')"
    >
      <div>
        <div class="flex items-center justify-between">
          <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--xs-text-muted)">
            <HardDrive class="h-3.5 w-3.5" /> 存储
          </span>
          <span class="font-mono-num text-[11px]" style="color: var(--xs-text-muted)">
            {{ systemDrive.pcieCurrent }}<template v-if="extraDriveCount > 0"> +{{ extraDriveCount }}盘</template>
          </span>
        </div>
        <h2 class="mt-2 truncate text-[14px] font-semibold" style="color: var(--xs-text)">
          {{ systemDrive.model }}
        </h2>
        <div class="mt-2 flex items-center gap-2">
          <div class="h-1.5 flex-1 overflow-hidden rounded-full" style="background: var(--xs-surface-muted)">
            <div
              class="h-full rounded-full transition-all"
              :style="{ width: `${systemDrive.healthPercent}%`, background: 'var(--xs-accent)' }"
            />
          </div>
          <span class="font-mono-num text-[11px]" style="color: var(--xs-text-secondary)">
            寿命 {{ systemDrive.healthPercent }}%
          </span>
        </div>
      </div>
      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px] tabular-nums" style="border-color: var(--xs-border-subtle); color: var(--xs-text-muted)">
        <span>{{ formatCapacity(systemDrive.capacityGb) }} · {{ systemDrive.protocol }}</span>
        <span>通电 {{ systemDrive.powerOnHours.toLocaleString('en-US') }} h</span>
      </div>
    </button>

    <!-- Display -->
    <button
      type="button"
      class="xs-card flex min-w-0 cursor-pointer flex-col justify-between p-3.5 text-left transition-colors hover:border-[var(--xs-accent-border)]"
      @click="emit('inspect-category', 'display')"
    >
      <div>
        <div class="flex items-center justify-between">
          <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--xs-text-muted)">
            <Monitor class="h-3.5 w-3.5" /> 显示器
          </span>
          <span class="font-mono-num text-[11px]" style="color: var(--xs-text-muted)">{{ primaryDisplay.panelType }}</span>
        </div>
        <h2 class="mt-2 truncate text-[14px] font-semibold" style="color: var(--xs-text)">
          {{ primaryDisplay.name }}
        </h2>
        <p class="mt-0.5 text-[12px] tabular-nums" style="color: var(--xs-text-secondary)">
          {{ primaryDisplay.resolution }} · {{ primaryDisplay.sizeInches }}"
        </p>
      </div>
      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px] tabular-nums" style="border-color: var(--xs-border-subtle); color: var(--xs-text-muted)">
        <span>
          {{ primaryDisplay.currentRefreshHz }} Hz
          <template v-if="primaryDisplay.currentRefreshHz < primaryDisplay.maxRefreshHz">（最高 {{ primaryDisplay.maxRefreshHz }} Hz）</template>
        </span>
        <span>{{ primaryDisplay.colorDepthBits }}-bit</span>
      </div>
    </button>

    <!-- Motherboard & BIOS (always visible on both laptop & desktop) -->
    <button
      type="button"
      class="xs-card flex min-w-0 cursor-pointer flex-col justify-between p-3.5 text-left transition-colors hover:border-[var(--xs-accent-border)]"
      @click="emit('inspect-category', 'motherboard')"
    >
      <div>
        <div class="flex items-center justify-between">
          <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--xs-text-muted)">
            <CircuitBoard class="h-3.5 w-3.5" /> 主板与固件
          </span>
          <span class="font-mono-num text-[11px]" style="color: var(--xs-text-muted)">{{ profile.motherboard.bootMode }}</span>
        </div>
        <h2 class="mt-2 truncate text-[14px] font-semibold" style="color: var(--xs-text)">
          {{ profile.motherboard.model }}
        </h2>
        <p class="mt-0.5 truncate text-[12px]" style="color: var(--xs-text-secondary)">
          {{ profile.motherboard.chipset }}
        </p>
      </div>
      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px] tabular-nums" style="border-color: var(--xs-border-subtle); color: var(--xs-text-muted)">
        <span>BIOS {{ profile.motherboard.biosVersion }}</span>
        <span>{{ profile.motherboard.biosDate }}</span>
      </div>
    </button>
  </section>
</template>
