export type SensorAccessMode = 'deep' | 'basic'

export interface VitalsSample {
  timestamp: number
  cpuTempC: number | null
  cpuClockGhz: number
  cpuUsagePct: number
  cpuPowerW: number | null
  gpuTempC: number | null
  gpuPowerW: number | null
  gpuUsagePct: number
  memoryUsedGb: number
  memoryUsagePct: number
  fanRpm: number | null
}

export type StressVerdict = 'idle' | 'running' | 'healthy' | 'throttled'

export interface StressTestSnapshot {
  running: boolean
  elapsedSec: number
  durationSec: number
  peakCpuTempC: number | null
  peakGpuTempC: number | null
  throttledDetected: boolean
  minSustainedClockGhz: number | null
  verdict: StressVerdict
  verdictTitle: string
  verdictDetail: string
}
