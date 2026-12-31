import { computeXScore } from '../benchmark/scoring'
import type { BenchmarkResult, BenchmarkStageKey } from '../types/benchmark'

export const BENCHMARK_STAGES: { key: BenchmarkStageKey; label: string; weightMs: number }[] = [
  { key: 'cpu-single', label: 'CPU 单核响应与算力', weightMs: 1100 },
  { key: 'cpu-multi', label: 'CPU 多核并行吞吐', weightMs: 1200 },
  { key: 'memory', label: '内存带宽与延迟', weightMs: 1000 },
  { key: 'storage', label: '硬盘顺序与 4K 随机读写', weightMs: 1300 },
  { key: 'gpu', label: 'GPU 基础图形与计算', weightMs: 1100 },
]

export const BASELINE_BENCHMARKS: Record<string, BenchmarkResult> = {
  'workstation-desktop': computeXScore(
    {
      cpuSinglePts: 2285,
      cpuSingleNote: 'Boost 5.20 GHz',
      cpuMultiPts: 16420,
      cpuMultiNote: '8C / 16T · 多核倍率 7.2x',
      memBandwidthGbS: 68.4,
      memLatencyNs: 68.2,
      memNote: '双通道 DDR5-6000',
      diskSeqReadMbS: 7120,
      diskSeqWriteMbS: 6480,
      diskRand4kMbS: 92,
      diskNote: 'PCIe 4.0 x4',
      gpuComputePts: 26840,
      gpuNote: 'RTX 4080S · 16GB',
    },
    [
      { id: 'office', label: '日常办公', tier: 'abundant', tierLabel: '充裕', summary: '多开浏览器、表格与会议软件毫无压力' },
      { id: 'dev', label: '开发编译', tier: 'abundant', tierLabel: '充裕', summary: '大型 Rust / C++ 编译与多容器并行流畅' },
      { id: 'video-4k', label: '4K 剪辑', tier: 'abundant', tierLabel: '充裕', summary: '多轨 4K 10bit 时间线实时预览与高速导出' },
      { id: 'gaming-1080p', label: '1080P 游戏', tier: 'abundant', tierLabel: '充裕', summary: '1080P/4K 高画质均具备极高帧率冗余' },
    ],
    '桌面旗舰级水准 · 基准线（10,000）约 1.6x',
    28,
    '2026-12-31 14:10',
  ),

  'laptop-ultrabook': computeXScore(
    {
      cpuSinglePts: 1610,
      cpuSingleNote: '持续负载下频率波动',
      cpuMultiPts: 7280,
      cpuMultiNote: '12C / 16T · 28W 功耗墙',
      memBandwidthGbS: 17.6,
      memLatencyNs: 89.5,
      memNote: '单通道 DDR4-2400',
      diskSeqReadMbS: 1640,
      diskSeqWriteMbS: 1210,
      diskRand4kMbS: 46,
      diskNote: 'PCIe 3.0 x2',
      gpuComputePts: 2890,
      gpuNote: 'Iris Xe · 受带宽影响',
    },
    [
      { id: 'office', label: '日常办公', tier: 'smooth', tierLabel: '流畅', summary: '文档、网页与轻度表格体验正常' },
      { id: 'dev', label: '开发编译', tier: 'capable', tierLabel: '胜任', summary: '中小型项目可用；双通道扩容后提升明显' },
      { id: 'video-4k', label: '4K 剪辑', tier: 'strained', tierLabel: '吃力', summary: '建议开启代理剪辑，直接拖曳多轨易卡顿' },
      { id: 'gaming-1080p', label: '1080P 游戏', tier: 'strained', tierLabel: '吃力', summary: '仅适合轻度网游或老游戏低画质运行' },
    ],
    '单通道与 PCIe x2 限制了核显与综合表现',
    29,
    '2026-12-31 14:10',
  ),

  'office-laptop': computeXScore(
    {
      cpuSinglePts: 1840,
      cpuSingleNote: 'Boost 4.80 GHz',
      cpuMultiPts: 11480,
      cpuMultiNote: '16C / 22T · 高能效',
      memBandwidthGbS: 56.2,
      memLatencyNs: 79.4,
      memNote: '双通道 LPDDR5X-7467',
      diskSeqReadMbS: 4890,
      diskSeqWriteMbS: 4120,
      diskRand4kMbS: 74,
      diskNote: 'PCIe 4.0 x4',
      gpuComputePts: 6420,
      gpuNote: 'Intel Arc 核显',
    },
    [
      { id: 'office', label: '日常办公', tier: 'abundant', tierLabel: '充裕', summary: '高频切换多窗口与视频会议非常流畅' },
      { id: 'dev', label: '开发编译', tier: 'smooth', tierLabel: '流畅', summary: '前端/后端常规开发与本地容器体验顺滑' },
      { id: 'video-4k', label: '4K 剪辑', tier: 'capable', tierLabel: '胜任', summary: '单轨 4K 剪辑与轻量调色可用' },
      { id: 'gaming-1080p', label: '1080P 游戏', tier: 'capable', tierLabel: '胜任', summary: '主流网游与中低画质独立游戏流畅运行' },
    ],
    '主流轻薄本优秀水准 · 接近基准线（10,000）',
    27,
    '2026-12-31 14:10',
  ),
}
