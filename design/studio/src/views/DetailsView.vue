<script setup lang="ts">
import type { HardwareProfile } from '@speclens/contracts'
import { computed, ref, watch } from 'vue'
import SpecTableCard, { type SpecRow } from '../components/details/SpecTableCard.vue'

type DetailCategory =
  | 'cpu'
  | 'gpu'
  | 'memory'
  | 'storage'
  | 'display'
  | 'motherboard'
  | 'battery'
  | 'os'

const props = defineProps<{
  profile: HardwareProfile
  initialCategory?: string
}>()

const active = ref<DetailCategory>('cpu')

watch(
  () => props.initialCategory,
  (val) => {
    const valid: DetailCategory[] = ['cpu', 'gpu', 'memory', 'storage', 'display', 'motherboard', 'battery', 'os']
    if (val && valid.includes(val as DetailCategory)) {
      active.value = val as DetailCategory
    }
  },
  { immediate: true },
)

const categories = computed(() => {
  const list: { id: DetailCategory; label: string }[] = [
    { id: 'cpu', label: '处理器' },
    { id: 'gpu', label: '显卡' },
    { id: 'memory', label: '内存' },
    { id: 'storage', label: '存储' },
    { id: 'display', label: '显示器' },
    { id: 'motherboard', label: '主板与 BIOS' },
  ]
  if (props.profile.battery?.present) {
    list.push({ id: 'battery', label: '电池' })
  }
  list.push({ id: 'os', label: '操作系统' })
  return list
})

const cpuRows = computed<SpecRow[]>(() => [
  { label: '型号', value: props.profile.cpu.model },
  { label: '架构 / 代号', value: props.profile.cpu.architecture },
  { label: '插槽封装', value: props.profile.cpu.socket, mono: true },
  { label: '制程工艺', value: props.profile.cpu.processNode, mono: true },
  { label: '核心 / 线程', value: `${props.profile.cpu.physicalCores} 核 / ${props.profile.cpu.logicalThreads} 线程（${props.profile.cpu.coreLayout}）` },
  { label: '基准 / 加速频率', value: `${props.profile.cpu.baseClockGhz.toFixed(2)} GHz / ${props.profile.cpu.boostClockGhz.toFixed(2)} GHz`, mono: true },
  { label: 'L2 / L3 缓存', value: `${props.profile.cpu.l2CacheMb} MB / ${props.profile.cpu.l3CacheMb} MB`, mono: true },
  { label: '标称热设计功耗', value: `${props.profile.cpu.tdpWatts} W`, mono: true },
  { label: '指令集扩展', value: props.profile.cpu.avxSupport, mono: true },
])

const memorySummaryRows = computed<SpecRow[]>(() => [
  { label: '总容量 / 类型', value: `${props.profile.memory.totalGb} GB ${props.profile.memory.type}` },
  {
    label: '通道模式',
    value: props.profile.memory.channelMode === 'dual' ? '双通道' : '单通道（建议扩容）',
    tone: props.profile.memory.channelMode === 'single' ? 'warning' : 'healthy',
  },
  {
    label: '运行 / 标称频率',
    value: `${props.profile.memory.currentSpeedMt} MT/s（标称 ${props.profile.memory.ratedSpeedMt} MT/s）`,
    mono: true,
    tone: props.profile.memory.currentSpeedMt < props.profile.memory.ratedSpeedMt ? 'warning' : 'default',
  },
  {
    label: 'XMP / EXPO 状态',
    value:
      props.profile.memory.xmpOrExpoEnabled === null
        ? '板载内存（出厂固定）'
        : props.profile.memory.xmpOrExpoEnabled
          ? '已开启'
          : '未开启（建议在 BIOS 中启用）',
    tone: props.profile.memory.xmpOrExpoEnabled === false ? 'warning' : 'default',
  },
  { label: '插槽占用', value: `${props.profile.memory.slotsUsed} / ${props.profile.memory.slotsTotal}`, mono: true },
])

const motherboardRows = computed<SpecRow[]>(() => [
  { label: '主板厂商', value: props.profile.motherboard.manufacturer },
  { label: '主板型号', value: props.profile.motherboard.model },
  { label: '芯片组', value: props.profile.motherboard.chipset },
  { label: 'BIOS 版本', value: props.profile.motherboard.biosVersion, mono: true },
  { label: 'BIOS 日期', value: props.profile.motherboard.biosDate, mono: true },
  { label: '引导模式', value: props.profile.motherboard.bootMode, mono: true },
  { label: '安全启动', value: props.profile.motherboard.secureBoot ? '已开启' : '未开启' },
  { label: 'TPM 安全芯片', value: props.profile.motherboard.tpmVersion, mono: true },
])

const batteryRows = computed<SpecRow[]>(() => {
  const b = props.profile.battery
  if (!b) return []
  return [
    { label: '设计容量', value: `${b.designCapacityWh.toFixed(1)} Wh`, mono: true },
    { label: '当前满充容量', value: `${b.fullChargeCapacityWh.toFixed(1)} Wh`, mono: true },
    {
      label: '健康度',
      value: `${b.healthPercent}%`,
      mono: true,
      tone: b.healthPercent < 70 ? 'critical' : b.healthPercent < 80 ? 'warning' : 'healthy',
    },
    { label: '循环次数', value: `${b.cycleCount} 次`, mono: true, tone: b.cycleCount >= 400 ? 'warning' : 'default' },
    {
      label: '当前供电状态',
      value: b.status === 'ac' ? '接通电源（已保护）' : b.status === 'charging' ? '充电中' : '电池供电中',
    },
  ]
})

const osRows = computed<SpecRow[]>(() => [
  { label: '操作系统', value: `${props.profile.os.name} ${props.profile.os.edition}` },
  { label: '内部版本', value: props.profile.os.build, mono: true },
  { label: '内核架构', value: props.profile.os.kernelArch, mono: true },
  { label: '计算机名', value: props.profile.os.hostname, mono: true },
  { label: '电源计划', value: props.profile.os.powerPlan },
  { label: '安装日期', value: props.profile.os.installDate, mono: true },
  { label: '连续运行时长', value: props.profile.os.uptimeLabel },
])
</script>

<template>
  <div class="mx-auto flex max-w-[1040px] flex-col gap-3.5">
    <div class="flex flex-wrap items-center gap-1.5">
      <button
        v-for="cat in categories"
        :key="cat.id"
        type="button"
        class="cursor-pointer rounded-lg border px-3 py-1.5 text-[12px] font-medium transition-colors"
        :style="
          active === cat.id
            ? { background: 'var(--sl-accent-soft)', borderColor: 'var(--sl-accent-border)', color: 'var(--sl-accent)' }
            : { background: 'var(--sl-surface)', borderColor: 'var(--sl-border)', color: 'var(--sl-text-secondary)' }
        "
        @click="active = cat.id"
      >
        {{ cat.label }}
      </button>
    </div>

    <SpecTableCard v-if="active === 'cpu'" title="处理器规格" subtitle="来自 CPUID 与系统拓扑接口" :rows="cpuRows" />

    <template v-else-if="active === 'gpu'">
      <SpecTableCard
        v-for="gpu in profile.gpus"
        :key="gpu.model"
        :title="gpu.model"
        :subtitle="gpu.kind === 'discrete' ? '独立显卡 · DXGI 主适配器' : '集成核显'"
        :rows="[
          { label: '制造商', value: gpu.vendor },
          { label: '显存', value: `${gpu.vramGb} GB ${gpu.vramType}`, mono: true },
          { label: '显存位宽', value: `${gpu.memoryBusBits}-bit`, mono: true },
          { label: 'PCIe 链路', value: `${gpu.pcieCurrent}（支持 ${gpu.pcieMax}）`, mono: true },
          { label: '驱动版本', value: gpu.driverVersion, mono: true },
          { label: 'DirectX 支持', value: gpu.directXLevel, mono: true },
        ]"
      />
    </template>

    <template v-else-if="active === 'memory'">
      <SpecTableCard title="内存控制器摘要" subtitle="来自 SMBIOS Type 16 / 17" :rows="memorySummaryRows" />
      <div class="grid grid-cols-1 gap-3 md:grid-cols-2">
        <div
          v-for="mod in profile.memory.modules"
          :key="mod.slotLabel"
          class="sl-card p-4"
        >
          <div class="flex items-center justify-between">
            <span class="font-mono-num text-[12px] font-semibold" style="color: var(--sl-text)">{{ mod.slotLabel }}</span>
            <span
              class="rounded px-1.5 py-0.5 text-[10.5px] font-medium"
              :style="
                mod.occupied
                  ? { background: 'var(--sl-accent-soft)', color: 'var(--sl-accent)' }
                  : { background: 'var(--sl-surface-muted)', color: 'var(--sl-text-muted)' }
              "
            >
              {{ mod.occupied ? `${mod.capacityGb} GB` : '空插槽' }}
            </span>
          </div>
          <template v-if="mod.occupied">
            <p class="mt-2 text-[12.5px] font-medium" style="color: var(--sl-text)">{{ mod.manufacturer ?? '未知厂商' }}</p>
            <p class="mt-0.5 font-mono-num text-[11.5px]" style="color: var(--sl-text-muted)">
              {{ mod.partNumber ?? mod.formFactor ?? '内存模块' }}
            </p>
            <div class="mt-2.5 flex flex-wrap gap-x-4 gap-y-1 text-[11.5px] tabular-nums" style="color: var(--sl-text-secondary)">
              <span>当前 {{ mod.currentSpeedMt }} MT/s</span>
              <span>标称 {{ mod.ratedSpeedMt }} MT/s</span>
              <span v-if="mod.timings">{{ mod.timings }}</span>
            </div>
          </template>
          <p v-else class="mt-2 text-[12px]" style="color: var(--sl-text-muted)">可用于加装同规格内存升级双通道。</p>
        </div>
      </div>
    </template>

    <template v-else-if="active === 'storage'">
      <SpecTableCard
        v-for="drive in profile.storage"
        :key="drive.model"
        :title="drive.model"
        :subtitle="`${drive.isSystemDrive ? '系统盘 · ' : ''}${drive.interfaceType} · ${drive.protocol}`"
        :rows="[
          { label: '容量 / 已用', value: `${drive.usedGb} GB / ${drive.capacityGb} GB`, mono: true },
          {
            label: 'PCIe 链路',
            value: `${drive.pcieCurrent}（硬件支持 ${drive.pcieMax}）`,
            mono: true,
            tone: drive.pcieCurrent !== drive.pcieMax ? 'warning' : 'default',
          },
          {
            label: 'SMART 健康度',
            value: `${drive.healthPercent}%`,
            mono: true,
            tone: drive.healthPercent < 70 ? 'critical' : drive.healthPercent < 85 ? 'warning' : 'healthy',
          },
          { label: '通电时间', value: `${drive.powerOnHours.toLocaleString('en-US')} 小时`, mono: true, tone: drive.powerOnHours >= 3500 ? 'warning' : 'default' },
          { label: '累计写入量 (TBW)', value: `${drive.totalBytesWrittenTb} TB`, mono: true },
          { label: '当前温度', value: drive.temperatureC !== null ? `${drive.temperatureC} °C` : '不可用', mono: true },
          { label: '固件版本', value: drive.firmware, mono: true },
        ]"
      />
    </template>

    <template v-else-if="active === 'display'">
      <SpecTableCard
        v-for="disp in profile.displays"
        :key="disp.name"
        :title="disp.name"
        :subtitle="`面板型号 ${disp.panelModel} · EDID 解析`"
        :rows="[
          { label: '面板类型 / 尺寸', value: `${disp.panelType} · ${disp.sizeInches} 英寸` },
          { label: '分辨率', value: disp.resolution, mono: true },
          {
            label: '刷新率',
            value: `${disp.currentRefreshHz} Hz（最高支持 ${disp.maxRefreshHz} Hz）`,
            mono: true,
            tone: disp.currentRefreshHz < disp.maxRefreshHz ? 'warning' : 'default',
          },
          { label: '色深', value: `${disp.colorDepthBits}-bit`, mono: true },
          { label: 'HDR 支持', value: disp.hdrSupported ? '支持' : '不支持' },
        ]"
      />
    </template>

    <SpecTableCard v-else-if="active === 'motherboard'" title="主板与固件" subtitle="SMBIOS Type 0 / 2" :rows="motherboardRows" />
    <SpecTableCard v-else-if="active === 'battery'" title="电池健康与损耗" subtitle="Windows Battery IOCTL" :rows="batteryRows" />
    <SpecTableCard v-else-if="active === 'os'" title="操作系统环境" :rows="osRows" />
  </div>
</template>
