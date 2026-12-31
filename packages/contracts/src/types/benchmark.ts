export type BenchmarkStageKey =
  | 'cpu-single'
  | 'cpu-multi'
  | 'memory'
  | 'storage'
  | 'gpu'

export interface BenchmarkReferenceBar {
  label: string
  percentOfRef: number
  note: string
}

export interface BenchmarkSubScore {
  key: BenchmarkStageKey
  label: string
  score: number
  primaryMetric: string
  secondaryMetric: string
  percentile: number
  reference: BenchmarkReferenceBar
}

export type WorkloadTier = 'abundant' | 'smooth' | 'capable' | 'strained'

export interface WorkloadRating {
  id: 'office' | 'dev' | 'video-4k' | 'gaming-1080p'
  label: string
  tier: WorkloadTier
  tierLabel: string
  summary: string
}

export interface BenchmarkProgress {
  running: boolean
  stageKey: BenchmarkStageKey | null
  stageLabel: string
  stageIndex: number
  totalStages: number
  percent: number
}

export interface BenchmarkResult {
  completedAt: string
  durationSec: number
  compositeScore: number
  positioningLabel: string
  subScores: BenchmarkSubScore[]
  workloads: WorkloadRating[]
}
