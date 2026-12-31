<script setup lang="ts">
import type { HardwareProfile } from '@x-spec/contracts'
import { BatteryCharging, Cable, Layers, Wifi } from 'lucide-vue-next'
import { computed } from 'vue'

const props = defineProps<{
  profile: HardwareProfile
}>()

const emit = defineEmits<{
  'inspect-category': [category: string]
}>()

const totalStorageGb = computed(() =>
  props.profile.storage.reduce((sum, d) => sum + d.capacityGb, 0),
)

const totalStorageLabel = computed(() =>
  totalStorageGb.value >= 1000
    ? `${(totalStorageGb.value / 1000).toFixed(totalStorageGb.value % 1000 === 0 ? 0 : 1)} TB`
    : `${totalStorageGb.value} GB`,
)

const batteryStatusLabel = computed(() => {
  const status = props.profile.battery?.status
  if (status === 'ac') return '接通电源'
  if (status === 'charging') return '充电中'
  if (status === 'full') return '已充满'
  return '电池供电'
})

const memoryUpgradeLabel = computed(() => {
  const form = props.profile.expansion.memoryFormFactor
  if (props.profile.memory.soldered) return `${form} · 不可扩展`
  return `${form} · 空余 ${props.profile.expansion.freeMemorySlots} 槽`
})
</script>

<template>
  <!-- Laptop adaptive row: Battery & Power + Upgradeability & Connectivity -->
  <section v-if="profile.battery?.present" class="grid grid-cols-1 gap-3 md:grid-cols-2">
    <button
      type="button"
      class="xs-card flex min-w-0 cursor-pointer flex-col justify-between p-3.5 text-left transition-colors hover:border-[var(--xs-accent-border)]"
      @click="emit('inspect-category', 'battery')"
    >
      <div class="flex items-center justify-between gap-3">
        <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--xs-text-muted)">
          <BatteryCharging class="h-3.5 w-3.5" /> 电池与供电
        </span>
        <span
          class="rounded px-1.5 py-0.5 text-[10.5px] font-medium"
          style="background: var(--xs-surface-muted); color: var(--xs-text-secondary)"
        >
          {{ batteryStatusLabel }}
        </span>
      </div>

      <div class="mt-2.5 flex items-baseline justify-between gap-3">
        <span class="font-mono-num text-[18px] font-semibold" style="color: var(--xs-text)">
          {{ profile.battery.healthPercent }}%
          <span class="ml-1 text-[11.5px] font-normal" style="color: var(--xs-text-muted)">容量保持</span>
        </span>
        <span class="font-mono-num text-[11.5px]" style="color: var(--xs-text-secondary)">
          {{ profile.battery.fullChargeCapacityWh }} / {{ profile.battery.designCapacityWh }} Wh
        </span>
      </div>

      <div class="mt-2 h-1.5 w-full overflow-hidden rounded-full" style="background: var(--xs-surface-muted)">
        <div
          class="h-full rounded-full transition-all"
          :style="{ width: `${profile.battery.healthPercent}%`, background: 'var(--xs-accent)' }"
        />
      </div>

      <div class="mt-2.5 flex items-center justify-between text-[11.5px] tabular-nums" style="color: var(--xs-text-muted)">
        <span>循环次数 {{ profile.battery.cycleCount }} 次</span>
        <span>电源计划：{{ profile.os.powerPlan }}</span>
      </div>
    </button>

    <button
      type="button"
      class="xs-card flex min-w-0 cursor-pointer flex-col justify-between p-3.5 text-left transition-colors hover:border-[var(--xs-accent-border)]"
      @click="emit('inspect-category', 'expansion')"
    >
      <div class="flex items-center justify-between gap-3">
        <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--xs-text-muted)">
          <Cable class="h-3.5 w-3.5" /> 扩展与连接
        </span>
        <span class="font-mono-num text-[11px]" style="color: var(--xs-text-muted)">{{ memoryUpgradeLabel }}</span>
      </div>

      <div class="mt-2.5 grid grid-cols-2 gap-3 text-[12px]">
        <div class="min-w-0">
          <span class="block text-[11px]" style="color: var(--xs-text-muted)">无线 / 蓝牙</span>
          <p class="mt-0.5 truncate font-medium" style="color: var(--xs-text)">
            {{ profile.expansion.networkAdapter }}
          </p>
        </div>
        <div class="min-w-0">
          <span class="block text-[11px]" style="color: var(--xs-text-muted)">声卡编解码</span>
          <p class="mt-0.5 truncate font-medium" style="color: var(--xs-text)">
            {{ profile.expansion.audioCodec }}
          </p>
        </div>
      </div>

      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px] tabular-nums" style="border-color: var(--xs-border-subtle); color: var(--xs-text-muted)">
        <span class="truncate pr-2">{{ profile.expansion.m2SpecNote }}</span>
        <span class="shrink-0">整机 {{ totalStorageLabel }}</span>
      </div>
    </button>
  </section>

  <!-- Desktop adaptive row: Expansion Slots + Network & Audio -->
  <section v-else class="grid grid-cols-1 gap-3 md:grid-cols-2">
    <button
      type="button"
      class="xs-card flex min-w-0 cursor-pointer flex-col justify-between p-3.5 text-left transition-colors hover:border-[var(--xs-accent-border)]"
      @click="emit('inspect-category', 'expansion')"
    >
      <div class="flex items-center justify-between">
        <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--xs-text-muted)">
          <Layers class="h-3.5 w-3.5" /> 扩展槽位
        </span>
        <span class="font-mono-num text-[11px]" style="color: var(--xs-text-muted)">整机 {{ totalStorageLabel }}</span>
      </div>

      <div class="mt-3 grid grid-cols-3 gap-2">
        <div class="rounded-lg px-2.5 py-2" style="background: var(--xs-surface-muted)">
          <span class="block text-[10.5px]" style="color: var(--xs-text-muted)">空余内存槽</span>
          <span class="font-mono-num text-[16px] font-semibold" style="color: var(--xs-text)">
            {{ profile.expansion.freeMemorySlots }}
            <span class="text-[11px] font-normal" style="color: var(--xs-text-muted)">/ {{ profile.memory.slotsTotal }}</span>
          </span>
        </div>
        <div class="rounded-lg px-2.5 py-2" style="background: var(--xs-surface-muted)">
          <span class="block text-[10.5px]" style="color: var(--xs-text-muted)">空余 M.2</span>
          <span class="font-mono-num text-[16px] font-semibold" style="color: var(--xs-text)">
            {{ profile.expansion.freeM2Slots }}
          </span>
        </div>
        <div class="rounded-lg px-2.5 py-2" style="background: var(--xs-surface-muted)">
          <span class="block text-[10.5px]" style="color: var(--xs-text-muted)">空余 PCIe</span>
          <span class="font-mono-num text-[16px] font-semibold" style="color: var(--xs-text)">
            {{ profile.expansion.freePcieSlots }}
          </span>
        </div>
      </div>
      <div class="mt-2.5 flex items-center justify-between text-[11px] tabular-nums" style="color: var(--xs-text-muted)">
        <span>内存形态：{{ profile.expansion.memoryFormFactor }}</span>
        <span class="truncate pl-2">{{ profile.expansion.m2SpecNote }}</span>
      </div>
    </button>

    <button
      type="button"
      class="xs-card flex min-w-0 cursor-pointer flex-col justify-between p-3.5 text-left transition-colors hover:border-[var(--xs-accent-border)]"
      @click="emit('inspect-category', 'expansion')"
    >
      <div class="flex items-center justify-between">
        <span class="inline-flex items-center gap-1.5 text-[11.5px] font-medium" style="color: var(--xs-text-muted)">
          <Wifi class="h-3.5 w-3.5" /> 网络与音频
        </span>
        <span class="font-mono-num text-[11px]" style="color: var(--xs-text-muted)">{{ profile.os.hostname }}</span>
      </div>

      <div class="mt-2.5 space-y-2 text-[12px]">
        <div class="flex items-center justify-between gap-3">
          <span class="shrink-0" style="color: var(--xs-text-muted)">网卡</span>
          <span class="truncate font-medium" style="color: var(--xs-text)">{{ profile.expansion.networkAdapter }}</span>
        </div>
        <div class="flex items-center justify-between gap-3">
          <span class="shrink-0" style="color: var(--xs-text-muted)">音频</span>
          <span class="truncate font-medium" style="color: var(--xs-text)">{{ profile.expansion.audioCodec }}</span>
        </div>
      </div>

      <div class="mt-3 flex items-center justify-between border-t pt-2.5 text-[11.5px]" style="border-color: var(--xs-border-subtle); color: var(--xs-text-muted)">
        <span>电源计划：{{ profile.os.powerPlan }}</span>
        <span>TPM {{ profile.motherboard.tpmVersion.split(' ')[0] }}</span>
      </div>
    </button>
  </section>
</template>
