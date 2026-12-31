<script setup lang="ts">
import type { HardwareProfile } from '@speclens/contracts'
import {
  BatteryCharging,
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
const primaryDisplay = computed(
  () => props.profile.displays.find((d) => d.isPrimary) ?? props.profile.displays[0],
)
const systemDrive = computed(
  () => props.profile.storage.find((s) => s.isSystemDrive) ?? props.profile.storage[0],
)
const extraDriveCount = computed(() => Math.max(0, props.profile.storage.length - 1))

function healthBarColor(pct: number): string {
  if (pct < 70) return 'var(--sl-rose)'
  if (pct < 85) return 'var(--sl-amber)'
  return 'var(--sl-emerald)'
}
</script>

<template>
  <section class="grid grid-cols-1 gap-3 md:grid-cols-2 lg:grid-cols-3">
    <!-- CPU -->
    <button
      type="button"
      class="sl-card group flex min-w-0 cursor-pointer flex-col justify-between p-4 text-left transition-colors hover:border-[var(--sl-accent-border)]"
      @click="emit('inspect-category', 'cpu')"
    >
      <div>
        <div class="flex items-center justify-between">
          <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--sl-text-muted)">
            <Cpu class="h-3.5 w-3.5" /> 处理器
          </span>
          <span class="font-mono-num text-[11px]" style="color: var(--sl-text-muted)">{{ profile.cpu.processNode }}</span>
        </div>
        <h2 class="mt-2 truncate text-[14px] font-semibold" style="color: var(--sl-text)">
          {{ profile.cpu.model }}
        </h2>
        <p class="mt-0.5 text-[12px] tabular-nums" style="color: var(--sl-text-secondary)">
          {{ profile.cpu.physicalCores }} 核 {{ profile.cpu.logicalThreads }} 线程 · {{ profile.cpu.coreLayout }}
        </p>
      </div>
      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px] tabular-nums" style="border-color: var(--sl-border-subtle); color: var(--sl-text-muted)">
        <span>{{ profile.cpu.baseClockGhz.toFixed(1) }} – {{ profile.cpu.boostClockGhz.toFixed(1) }} GHz</span>
        <span>L3 {{ profile.cpu.l3CacheMb }} MB</span>
      </div>
    </button>

    <!-- GPU -->
    <button
      type="button"
      class="sl-card group flex min-w-0 cursor-pointer flex-col justify-between p-4 text-left transition-colors hover:border-[var(--sl-accent-border)]"
      @click="emit('inspect-category', 'gpu')"
    >
      <div>
        <div class="flex items-center justify-between">
          <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--sl-text-muted)">
            <TvMinimal class="h-3.5 w-3.5" /> 显卡
          </span>
          <span
            class="rounded px-1.5 py-0.5 text-[10px] font-medium"
            style="background: var(--sl-surface-muted); color: var(--sl-text-secondary)"
          >
            {{ primaryGpu.kind === 'discrete' ? '独立显卡' : '集成核显' }}
          </span>
        </div>
        <h2 class="mt-2 truncate text-[14px] font-semibold" style="color: var(--sl-text)">
          {{ primaryGpu.model }}
        </h2>
        <p class="mt-0.5 text-[12px] tabular-nums" style="color: var(--sl-text-secondary)">
          {{ primaryGpu.kind === 'discrete' ? `${primaryGpu.vramGb} GB ${primaryGpu.vramType}` : primaryGpu.vramType }}
        </p>
      </div>
      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px] tabular-nums" style="border-color: var(--sl-border-subtle); color: var(--sl-text-muted)">
        <span>{{ primaryGpu.pcieCurrent }}</span>
        <span class="truncate pl-2">驱动 {{ primaryGpu.driverVersion.split(' ')[0] }}</span>
      </div>
    </button>

    <!-- Memory -->
    <button
      type="button"
      class="sl-card group flex min-w-0 cursor-pointer flex-col justify-between p-4 text-left transition-colors hover:border-[var(--sl-accent-border)]"
      @click="emit('inspect-category', 'memory')"
    >
      <div>
        <div class="flex items-center justify-between">
          <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--sl-text-muted)">
            <MemoryStick class="h-3.5 w-3.5" /> 内存
          </span>
          <span
            class="rounded px-1.5 py-0.5 text-[10px] font-medium"
            :style="
              profile.memory.channelMode === 'single'
                ? { background: 'var(--sl-amber-soft)', color: 'var(--sl-amber)' }
                : { background: 'var(--sl-emerald-soft)', color: 'var(--sl-emerald)' }
            "
          >
            {{ profile.memory.channelMode === 'dual' ? '双通道' : '单通道' }}
          </span>
        </div>
        <h2 class="mt-2 text-[14px] font-semibold tabular-nums" style="color: var(--sl-text)">
          {{ profile.memory.totalGb }} GB {{ profile.memory.type }}
        </h2>
        <p class="mt-0.5 text-[12px] tabular-nums" style="color: var(--sl-text-secondary)">
          当前 {{ profile.memory.currentSpeedMt }} MT/s
          <span v-if="profile.memory.currentSpeedMt < profile.memory.ratedSpeedMt" style="color: var(--sl-amber)">
            （标称 {{ profile.memory.ratedSpeedMt }}）
          </span>
        </p>
      </div>
      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px]" style="border-color: var(--sl-border-subtle); color: var(--sl-text-muted)">
        <div class="flex items-center gap-1.5">
          <span
            v-for="mod in profile.memory.modules"
            :key="mod.slotLabel"
            :title="mod.occupied ? `${mod.slotLabel}: ${mod.capacityGb}GB` : `${mod.slotLabel}: 空槽`"
            class="h-2.5 w-5 rounded-[3px] border"
            :style="
              mod.occupied
                ? { background: 'var(--sl-accent)', borderColor: 'var(--sl-accent)' }
                : { background: 'transparent', borderColor: 'var(--sl-border)' }
            "
          />
        </div>
        <span class="tabular-nums">{{ profile.memory.slotsUsed }}/{{ profile.memory.slotsTotal }} {{ profile.memory.soldered ? '板载' : '插槽' }}</span>
      </div>
    </button>

    <!-- Storage -->
    <button
      type="button"
      class="sl-card group flex min-w-0 cursor-pointer flex-col justify-between p-4 text-left transition-colors hover:border-[var(--sl-accent-border)]"
      @click="emit('inspect-category', 'storage')"
    >
      <div>
        <div class="flex items-center justify-between">
          <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--sl-text-muted)">
            <HardDrive class="h-3.5 w-3.5" /> 存储
          </span>
          <span class="font-mono-num text-[11px]" style="color: var(--sl-text-muted)">
            {{ systemDrive.pcieCurrent }}<span v-if="extraDriveCount > 0"> +{{ extraDriveCount }}盘</span>
          </span>
        </div>
        <h2 class="mt-2 truncate text-[14px] font-semibold" style="color: var(--sl-text)">
          {{ systemDrive.model }}
        </h2>
        <div class="mt-2 flex items-center gap-2">
          <div class="h-1.5 flex-1 overflow-hidden rounded-full" style="background: var(--sl-surface-muted)">
            <div
              class="h-full rounded-full transition-all"
              :style="{ width: `${systemDrive.healthPercent}%`, background: healthBarColor(systemDrive.healthPercent) }"
            />
          </div>
          <span class="font-mono-num text-[11px] font-medium" :style="{ color: healthBarColor(systemDrive.healthPercent) }">
            {{ systemDrive.healthPercent }}%
          </span>
        </div>
      </div>
      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px] tabular-nums" style="border-color: var(--sl-border-subtle); color: var(--sl-text-muted)">
        <span>{{ systemDrive.capacityGb >= 1000 ? `${(systemDrive.capacityGb / 1000).toFixed(0)} TB` : `${systemDrive.capacityGb} GB` }} · {{ systemDrive.protocol }}</span>
        <span>通电 {{ systemDrive.powerOnHours.toLocaleString('en-US') }} h</span>
      </div>
    </button>

    <!-- Display -->
    <button
      type="button"
      class="sl-card group flex min-w-0 cursor-pointer flex-col justify-between p-4 text-left transition-colors hover:border-[var(--sl-accent-border)]"
      @click="emit('inspect-category', 'display')"
    >
      <div>
        <div class="flex items-center justify-between">
          <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--sl-text-muted)">
            <Monitor class="h-3.5 w-3.5" /> 显示器
          </span>
          <span class="font-mono-num text-[11px]" style="color: var(--sl-text-muted)">{{ primaryDisplay.panelType }}</span>
        </div>
        <h2 class="mt-2 truncate text-[14px] font-semibold" style="color: var(--sl-text)">
          {{ primaryDisplay.name }}
        </h2>
        <p class="mt-0.5 text-[12px] tabular-nums" style="color: var(--sl-text-secondary)">
          {{ primaryDisplay.resolution }} · {{ primaryDisplay.sizeInches }}"
        </p>
      </div>
      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px] tabular-nums" style="border-color: var(--sl-border-subtle); color: var(--sl-text-muted)">
        <span :style="primaryDisplay.currentRefreshHz < primaryDisplay.maxRefreshHz ? { color: 'var(--sl-amber)' } : {}">
          当前 {{ primaryDisplay.currentRefreshHz }} Hz
          <template v-if="primaryDisplay.currentRefreshHz < primaryDisplay.maxRefreshHz">/ 支持 {{ primaryDisplay.maxRefreshHz }} Hz</template>
        </span>
        <span>{{ primaryDisplay.colorDepthBits }}-bit</span>
      </div>
    </button>

    <!-- Battery or Motherboard -->
    <button
      v-if="profile.battery?.present"
      type="button"
      class="sl-card group flex min-w-0 cursor-pointer flex-col justify-between p-4 text-left transition-colors hover:border-[var(--sl-accent-border)]"
      @click="emit('inspect-category', 'battery')"
    >
      <div>
        <div class="flex items-center justify-between">
          <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--sl-text-muted)">
            <BatteryCharging class="h-3.5 w-3.5" /> 电池健康
          </span>
          <span class="font-mono-num text-[11px]" style="color: var(--sl-text-muted)">{{ profile.battery.cycleCount }} 循环</span>
        </div>
        <h2 class="mt-2 text-[14px] font-semibold tabular-nums" style="color: var(--sl-text)">
          {{ profile.battery.healthPercent }}% 剩余健康度
        </h2>
        <div class="mt-2 h-1.5 w-full overflow-hidden rounded-full" style="background: var(--sl-surface-muted)">
          <div
            class="h-full rounded-full transition-all"
            :style="{ width: `${profile.battery.healthPercent}%`, background: healthBarColor(profile.battery.healthPercent) }"
          />
        </div>
      </div>
      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px] tabular-nums" style="border-color: var(--sl-border-subtle); color: var(--sl-text-muted)">
        <span>满充 {{ profile.battery.fullChargeCapacityWh }} Wh</span>
        <span>设计 {{ profile.battery.designCapacityWh }} Wh</span>
      </div>
    </button>

    <button
      v-else
      type="button"
      class="sl-card group flex min-w-0 cursor-pointer flex-col justify-between p-4 text-left transition-colors hover:border-[var(--sl-accent-border)]"
      @click="emit('inspect-category', 'motherboard')"
    >
      <div>
        <div class="flex items-center justify-between">
          <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--sl-text-muted)">
            <CircuitBoard class="h-3.5 w-3.5" /> 主板与固件
          </span>
          <span class="font-mono-num text-[11px]" style="color: var(--sl-text-muted)">{{ profile.motherboard.chipset }}</span>
        </div>
        <h2 class="mt-2 truncate text-[14px] font-semibold" style="color: var(--sl-text)">
          {{ profile.motherboard.model }}
        </h2>
        <p class="mt-0.5 truncate text-[12px]" style="color: var(--sl-text-secondary)">
          {{ profile.motherboard.manufacturer }}
        </p>
      </div>
      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px] tabular-nums" style="border-color: var(--sl-border-subtle); color: var(--sl-text-muted)">
        <span>BIOS {{ profile.motherboard.biosVersion }}</span>
        <span>{{ profile.motherboard.bootMode }} · TPM 2.0</span>
      </div>
    </button>
  </section>
</template>
