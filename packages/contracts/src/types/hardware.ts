export type DeviceCategory = 'desktop' | 'laptop' | 'workstation'

export interface CpuSpec {
  model: string
  vendor: 'AMD' | 'Intel'
  architecture: string
  socket: string
  processNode: string
  physicalCores: number
  logicalThreads: number
  coreLayout: string
  baseClockGhz: number
  boostClockGhz: number
  l2CacheMb: number
  l3CacheMb: number
  tdpWatts: number
  avxSupport: string
}

export interface GpuSpec {
  model: string
  vendor: 'NVIDIA' | 'AMD' | 'Intel'
  kind: 'discrete' | 'integrated'
  vramGb: number
  vramType: string
  memoryBusBits: number
  pcieCurrent: string
  pcieMax: string
  driverVersion: string
  directXLevel: string
  isPrimaryDisplay: boolean
}

export interface MemoryModule {
  slotLabel: string
  occupied: boolean
  capacityGb?: number
  manufacturer?: string
  partNumber?: string
  ratedSpeedMt?: number
  currentSpeedMt?: number
  formFactor?: 'DIMM' | 'SO-DIMM' | 'Soldered'
  timings?: string
}

export interface MemorySpec {
  totalGb: number
  type: 'DDR4' | 'DDR5' | 'LPDDR5' | 'LPDDR5X'
  channelMode: 'single' | 'dual' | 'quad'
  slotsTotal: number
  slotsUsed: number
  ratedSpeedMt: number
  currentSpeedMt: number
  xmpOrExpoEnabled: boolean | null
  soldered: boolean
  modules: MemoryModule[]
}

export interface StorageSpec {
  model: string
  interfaceType: 'NVMe' | 'SATA'
  protocol: string
  capacityGb: number
  usedGb: number
  pcieCurrent: string
  pcieMax: string
  healthPercent: number
  powerOnHours: number
  totalBytesWrittenTb: number
  temperatureC: number | null
  firmware: string
  isSystemDrive: boolean
}

export interface DisplaySpec {
  name: string
  panelModel: string
  sizeInches: number
  resolution: string
  currentRefreshHz: number
  maxRefreshHz: number
  panelType: 'IPS' | 'OLED' | 'VA' | 'Mini-LED'
  colorDepthBits: number
  hdrSupported: boolean
  isPrimary: boolean
}

export interface MotherboardSpec {
  manufacturer: string
  model: string
  chipset: string
  biosVersion: string
  biosDate: string
  bootMode: 'UEFI' | 'Legacy'
  secureBoot: boolean
  tpmVersion: string
}

export interface BatterySpec {
  present: boolean
  designCapacityWh: number
  fullChargeCapacityWh: number
  healthPercent: number
  cycleCount: number
  status: 'charging' | 'discharging' | 'full' | 'ac'
}

export interface SystemIdentity {
  brand: string
  model: string
  skuOrSpec: string
  sourceLabel: '整机型号' | '主板型号'
}

export interface ExpansionSpec {
  freeMemorySlots: number
  freeM2Slots: number
  freePcieSlots: number
  memoryFormFactor: 'DIMM' | 'SO-DIMM' | '板载'
  m2SpecNote: string
  networkAdapter: string
  audioCodec: string
}

export interface OsSpec {
  name: string
  edition: string
  build: string
  kernelArch: string
  installDate: string
  uptimeLabel: string
  hostname: string
  powerPlan: string
}

export interface HardwareProfile {
  id: string
  displayName: string
  subtitle: string
  category: DeviceCategory
  collectedAt: string
  identity: SystemIdentity
  cpu: CpuSpec
  gpus: GpuSpec[]
  memory: MemorySpec
  storage: StorageSpec[]
  displays: DisplaySpec[]
  motherboard: MotherboardSpec
  battery: BatterySpec | null
  expansion: ExpansionSpec
  os: OsSpec
}
