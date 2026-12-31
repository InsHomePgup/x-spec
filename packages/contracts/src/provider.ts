import type { BenchmarkProgress, BenchmarkResult } from './types/benchmark'
import type { HealthSummary } from './types/diagnostics'
import type { HardwareProfile } from './types/hardware'
import type { SensorAccessMode, StressTestSnapshot, VitalsSample } from './types/vitals'

export type MockScenarioId = 'workstation-desktop' | 'used-laptop' | 'office-laptop'

export interface ScenarioMeta {
  id: MockScenarioId
  shortLabel: string
  description: string
}

export interface HardwareProvider {
  readonly mode: 'mock' | 'tauri'
  getProfile(scenarioId?: MockScenarioId): Promise<HardwareProfile>
  runDiagnostics(profile: HardwareProfile): HealthSummary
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
  evaluateStressSnapshot(
    profile: HardwareProfile,
    sensorMode: SensorAccessMode,
    elapsedSec: number,
    durationSec: number,
  ): StressTestSnapshot
  exportMarkdown(
    profile: HardwareProfile,
    health: HealthSummary,
    benchmark?: BenchmarkResult | null,
  ): string
}
