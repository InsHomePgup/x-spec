export type BenchmarkStageKey =
  | 'cpu-single'
  | 'cpu-multi'
  | 'memory'
  | 'storage'
  | 'gpu'

export type ScoreTier = 'S+' | 'S' | 'A+' | 'A' | 'B+' | 'B' | 'C+' | 'C'

export interface RawBenchmarkMetrics {
  cpuSinglePts: number
  cpuSingleNote: string
  cpuMultiPts: number
  cpuMultiNote: string
  memBandwidthGbS: number
  memLatencyNs: number
  memNote: string
  diskSeqReadMbS: number
  diskSeqWriteMbS: number
  diskRand4kMbS: number
  diskNote: string
  gpuComputePts: number
  gpuNote: string
}

export interface BenchmarkReferenceBar {
  label: string
  percentOfRef: number
  note: string
}

export interface BenchmarkSubScore {
  key: BenchmarkStageKey
  label: string
  score: number
  weightPercent: number
  primaryMetric: string
  secondaryMetric: string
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
  algorithmVersion: 'X-Score v1'
  completedAt: string
  durationSec: number
  totalScore: number
  tier: ScoreTier
  tierLabel: string
  arithmeticScore: number
  geometricScore: number
  positioningLabel: string
  subScores: BenchmarkSubScore[]
  workloads: WorkloadRating[]
}
