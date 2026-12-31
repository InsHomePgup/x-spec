import type {
  BenchmarkResult,
  BenchmarkStageKey,
  BenchmarkSubScore,
  RawBenchmarkMetrics,
  ScoreTier,
  WorkloadRating,
} from '../types/benchmark'
import type { HardwareProfile } from '../types/hardware'

export const XSCORE_ALGORITHM_VERSION = 'X-Score v1' as const

export const XSCORE_WEIGHTS: Record<BenchmarkStageKey, number> = {
  'cpu-single': 0.2,
  'cpu-multi': 0.25,
  gpu: 0.3,
  memory: 0.1,
  storage: 0.15,
}

export const XSCORE_BASELINES = {
  cpuSinglePts: 1700,
  cpuMultiPts: 11200,
  gpuComputePts: 11100,
  memoryEffective: 52,
  memoryRefLatencyNs: 75,
  diskRefSeqMbS: 4500,
  diskRefRand4kMbS: 70,
} as const

export interface TierRule {
  tier: ScoreTier
  minScore: number
  label: string
}

export const XSCORE_TIERS: TierRule[] = [
  { tier: 'S+', minScore: 16000, label: '旗舰性能' },
  { tier: 'S', minScore: 13000, label: '高端主力' },
  { tier: 'A+', minScore: 10500, label: '进阶主流' },
  { tier: 'A', minScore: 8500, label: '主流甜点' },
  { tier: 'B+', minScore: 6800, label: '均衡轻薄' },
  { tier: 'B', minScore: 5200, label: '常规办公' },
  { tier: 'C+', minScore: 3800, label: '轻量日常' },
  { tier: 'C', minScore: 0, label: '基础够用' },
]

function resolveTier(totalScore: number): { tier: ScoreTier; label: string } {
  const hit = XSCORE_TIERS.find((rule) => totalScore >= rule.minScore)
  return hit ? { tier: hit.tier, label: hit.label } : { tier: 'C', label: '基础够用' }
}

function formatDiffPct(ratio: number): string {
  const pct = Math.round((ratio - 1) * 100)
  return pct >= 0 ? `+${pct}%` : `${pct}%`
}

export function computeXScore(
  raw: RawBenchmarkMetrics,
  workloads: WorkloadRating[],
  positioningLabel: string,
  durationSec: number,
  completedAt: string,
): BenchmarkResult {
  const cpuSingleRatio = raw.cpuSinglePts / XSCORE_BASELINES.cpuSinglePts
  const cpuMultiRatio = raw.cpuMultiPts / XSCORE_BASELINES.cpuMultiPts
  const gpuRatio = raw.gpuComputePts / XSCORE_BASELINES.gpuComputePts

  const memEffective =
    raw.memBandwidthGbS * Math.pow(XSCORE_BASELINES.memoryRefLatencyNs / Math.max(20, raw.memLatencyNs), 0.35)
  const memRatio = memEffective / XSCORE_BASELINES.memoryEffective

  const seqAvg = (raw.diskSeqReadMbS + raw.diskSeqWriteMbS) / 2
  const diskRatio =
    0.4 * (seqAvg / XSCORE_BASELINES.diskRefSeqMbS) +
    0.6 * (raw.diskRand4kMbS / XSCORE_BASELINES.diskRefRand4kMbS)

  const subScores: BenchmarkSubScore[] = [
    {
      key: 'cpu-single',
      label: 'CPU 单核',
      score: Math.round(10000 * cpuSingleRatio),
      weightPercent: Math.round(XSCORE_WEIGHTS['cpu-single'] * 100),
      primaryMetric: `${raw.cpuSinglePts.toLocaleString('en-US')} pts`,
      secondaryMetric: raw.cpuSingleNote,
      reference: {
        label: '对比 i5-13400',
        percentOfRef: Math.round(cpuSingleRatio * 100),
        note: formatDiffPct(cpuSingleRatio),
      },
    },
    {
      key: 'cpu-multi',
      label: 'CPU 多核',
      score: Math.round(10000 * cpuMultiRatio),
      weightPercent: Math.round(XSCORE_WEIGHTS['cpu-multi'] * 100),
      primaryMetric: `${raw.cpuMultiPts.toLocaleString('en-US')} pts`,
      secondaryMetric: raw.cpuMultiNote,
      reference: {
        label: '对比 i5-13400',
        percentOfRef: Math.round(cpuMultiRatio * 100),
        note: formatDiffPct(cpuMultiRatio),
      },
    },
    {
      key: 'gpu',
      label: 'GPU 计算',
      score: Math.round(10000 * gpuRatio),
      weightPercent: Math.round(XSCORE_WEIGHTS.gpu * 100),
      primaryMetric: `${raw.gpuComputePts.toLocaleString('en-US')} pts`,
      secondaryMetric: raw.gpuNote,
      reference: {
        label: '对比 RTX 4060',
        percentOfRef: Math.round(gpuRatio * 100),
        note: formatDiffPct(gpuRatio),
      },
    },
    {
      key: 'memory',
      label: '内存',
      score: Math.round(10000 * memRatio),
      weightPercent: Math.round(XSCORE_WEIGHTS.memory * 100),
      primaryMetric: `${raw.memBandwidthGbS.toFixed(1)} GB/s`,
      secondaryMetric: `延迟 ${raw.memLatencyNs.toFixed(1)} ns · ${raw.memNote}`,
      reference: {
        label: '对比 DDR5-5200 基准',
        percentOfRef: Math.round(memRatio * 100),
        note: formatDiffPct(memRatio),
      },
    },
    {
      key: 'storage',
      label: '系统盘',
      score: Math.round(10000 * diskRatio),
      weightPercent: Math.round(XSCORE_WEIGHTS.storage * 100),
      primaryMetric: `${raw.diskSeqReadMbS.toLocaleString('en-US')} MB/s`,
      secondaryMetric: `写 ${raw.diskSeqWriteMbS.toLocaleString('en-US')} · 4K ${raw.diskRand4kMbS}`,
      reference: {
        label: '对比主流 PCIe 4.0',
        percentOfRef: Math.round(diskRatio * 100),
        note: formatDiffPct(diskRatio),
      },
    },
  ]

  const arithmeticRaw = subScores.reduce(
    (sum, s) => sum + XSCORE_WEIGHTS[s.key] * s.score,
    0,
  )
  const logWeightedSum = subScores.reduce(
    (sum, s) => sum + XSCORE_WEIGHTS[s.key] * Math.log(Math.max(100, s.score)),
    0,
  )
  const geometricRaw = Math.exp(logWeightedSum)

  const arithmeticScore = Math.round(arithmeticRaw)
  const geometricScore = Math.round(geometricRaw)
  const totalScore = Math.round(0.7 * arithmeticRaw + 0.3 * geometricRaw)
  const { tier, label: tierLabel } = resolveTier(totalScore)

  return {
    algorithmVersion: XSCORE_ALGORITHM_VERSION,
    completedAt,
    durationSec,
    totalScore,
    tier,
    tierLabel,
    arithmeticScore,
    geometricScore,
    positioningLabel,
    subScores,
    workloads,
  }
}

export function formatBattleReport(profile: HardwareProfile, result: BenchmarkResult): string {
  const scoreMap = Object.fromEntries(
    result.subScores.map((s) => [s.key, s.score.toLocaleString('en-US')]),
  ) as Record<BenchmarkStageKey, string>

  const primaryGpu = profile.gpus.find((g) => g.isPrimaryDisplay) ?? profile.gpus[0]

  return [
    `[X-Spec · 窗明几净] ${result.algorithmVersion} 战绩`,
    `设备：${profile.identity.brand} ${profile.identity.model}`,
    `配置：${profile.cpu.model} / ${primaryGpu.model} / ${profile.memory.totalGb}GB ${profile.memory.type}`,
    `总分：${result.totalScore.toLocaleString('en-US')}（${result.tier} · ${result.tierLabel}）`,
    `子项：单核 ${scoreMap['cpu-single']} | 多核 ${scoreMap['cpu-multi']} | GPU ${scoreMap.gpu} | 内存 ${scoreMap.memory} | 硬盘 ${scoreMap.storage}`,
  ].join('\n')
}
