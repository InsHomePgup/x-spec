import { invoke } from '@tauri-apps/api/core'
import {
  MockHardwareProvider,
  type BenchmarkProgress,
  type BenchmarkResult,
  type HardwareProfile,
  type HardwareProvider,
  type SensorAccessMode,
  type StressTestSnapshot,
  type VitalsSample,
} from '@x-spec/contracts'

export interface RuntimeInfo {
  isElevated: boolean
  version: string
  platform: string
}

const fallbackHelper = new MockHardwareProvider()

export class TauriHardwareProvider implements HardwareProvider {
  readonly mode = 'tauri' as const

  async getRuntimeInfo(): Promise<RuntimeInfo> {
    return invoke<RuntimeInfo>('get_runtime_info')
  }

  async getProfile(): Promise<HardwareProfile> {
    return invoke<HardwareProfile>('get_hardware_profile')
  }

  getBaselineBenchmark(profileId: string): BenchmarkResult {
    return fallbackHelper.getBaselineBenchmark(profileId)
  }

  async runBenchmark(
    profileId: string,
    onProgress: (progress: BenchmarkProgress) => void,
  ): Promise<BenchmarkResult> {
    // Phase 3 will replace this transitional runner with native Rust compute/IO benchmarks.
    return fallbackHelper.runBenchmark(profileId, onProgress)
  }

  sampleVitals(
    profile: HardwareProfile,
    _sensorMode: SensorAccessMode,
    _tick: number,
    _isStressing: boolean,
  ): VitalsSample {
    return {
      timestamp: Date.now(),
      cpuTempC: null,
      cpuClockGhz: profile.cpu.baseClockGhz,
      cpuUsagePct: 0,
      cpuPowerW: null,
      gpuTempC: null,
      gpuPowerW: null,
      gpuUsagePct: 0,
      memoryUsedGb: 0,
      memoryUsagePct: 0,
      fanRpm: null,
    }
  }

  async sampleVitalsAsync(): Promise<VitalsSample> {
    return invoke<VitalsSample>('sample_vitals')
  }

  evaluateStressSnapshot(
    profile: HardwareProfile,
    sensorMode: SensorAccessMode,
    elapsedSec: number,
    durationSec: number,
  ): StressTestSnapshot {
    return fallbackHelper.evaluateStressSnapshot(profile, sensorMode, elapsedSec, durationSec)
  }

  exportMarkdown(profile: HardwareProfile, benchmark?: BenchmarkResult | null): string {
    return fallbackHelper.exportMarkdown(profile, benchmark)
  }
}
