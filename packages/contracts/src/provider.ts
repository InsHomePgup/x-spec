import type { BenchmarkProgress, BenchmarkResult } from './types/benchmark'
import type { HardwareProfile } from './types/hardware'
import type { SensorAccessMode, StressTestSnapshot, VitalsSample } from './types/vitals'

export type MockScenarioId = 'workstation-desktop' | 'laptop-ultrabook' | 'office-laptop'

export interface ScenarioMeta {
  id: MockScenarioId
  shortLabel: string
  description: string
}

export interface HardwareProvider {
  readonly mode: 'mock' | 'tauri'
  getProfile(scenarioId?: MockScenarioId): Promise<HardwareProfile>
  getBaselineBenchmark(profileId: string): BenchmarkResult
  runBenchmark(
    profileId: string,
    onProgress: (progress: BenchmarkProgress) => void,
  ): Promise<BenchmarkResult>
  sampleVitals(
    profile: HardwareProfile,
    sensorMode: SensorAccessMode,
    tick: number,
    isStressing: boolean,
  ): VitalsSample
  sampleVitalsAsync?(
    profile: HardwareProfile,
    sensorMode: SensorAccessMode,
    tick: number,
    isStressing: boolean,
  ): Promise<VitalsSample>
  evaluateStressSnapshot(
    profile: HardwareProfile,
    sensorMode: SensorAccessMode,
    elapsedSec: number,
    durationSec: number,
  ): StressTestSnapshot
  exportMarkdown(
    profile: HardwareProfile,
    benchmark?: BenchmarkResult | null,
  ): string
}
