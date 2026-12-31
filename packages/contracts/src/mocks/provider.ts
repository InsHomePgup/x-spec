import type { HardwareProvider, MockScenarioId } from '../provider'
import type { BenchmarkProgress, BenchmarkResult } from '../types/benchmark'
import type { HardwareProfile } from '../types/hardware'
import type { SensorAccessMode, StressTestSnapshot, VitalsSample } from '../types/vitals'
import { BASELINE_BENCHMARKS, BENCHMARK_STAGES } from './benchmarks'
import { MOCK_PROFILES } from './profiles'

function wave(seed: number, amplitude: number): number {
  return Math.sin(seed * 0.65) * amplitude * 0.65 + Math.cos(seed * 1.37) * amplitude * 0.35
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value))
}

function round1(value: number): number {
  return Math.round(value * 10) / 10
}

export class MockHardwareProvider implements HardwareProvider {
  readonly mode = 'mock' as const

  async getProfile(scenarioId: MockScenarioId = 'workstation-desktop'): Promise<HardwareProfile> {
    await new Promise((resolve) => setTimeout(resolve, 160))
    return structuredClone(MOCK_PROFILES[scenarioId])
  }

  getBaselineBenchmark(profileId: string): BenchmarkResult {
    return structuredClone(BASELINE_BENCHMARKS[profileId] ?? BASELINE_BENCHMARKS['workstation-desktop'])
  }

  async runBenchmark(
    profileId: string,
    onProgress: (progress: BenchmarkProgress) => void,
  ): Promise<BenchmarkResult> {
    const totalStages = BENCHMARK_STAGES.length
    for (let i = 0; i < totalStages; i++) {
      const stage = BENCHMARK_STAGES[i]
      const steps = 4
      for (let s = 1; s <= steps; s++) {
        const overallPct = Math.round(((i + s / steps) / totalStages) * 100)
        onProgress({
          running: true,
          stageKey: stage.key,
          stageLabel: stage.label,
          stageIndex: i + 1,
          totalStages,
          percent: overallPct,
        })
        await new Promise((resolve) => setTimeout(resolve, stage.weightMs / steps))
      }
    }

    onProgress({
      running: false,
      stageKey: null,
      stageLabel: '测试完成',
      stageIndex: totalStages,
      totalStages,
      percent: 100,
    })

    const base = this.getBaselineBenchmark(profileId)
    base.completedAt = new Date().toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit' })
    return base
  }

  sampleVitals(
    profile: HardwareProfile,
    sensorMode: SensorAccessMode,
    tick: number,
    isStressing: boolean,
  ): VitalsSample {
    const isDesktop = profile.category === 'desktop'
    const isUltrabook = profile.id === 'laptop-ultrabook'
    const hasDiscrete = profile.gpus.some((g) => g.kind === 'discrete')

    const baseCpuUsage = isStressing ? 96 : isDesktop ? 14 : isUltrabook ? 22 : 17
    const cpuUsagePct = Math.round(clamp(baseCpuUsage + wave(tick, isStressing ? 3 : 7), 4, 100))

    const baseClock = isStressing
      ? isUltrabook
        ? 2.35
        : isDesktop
          ? 4.95
          : 3.65
      : isDesktop
        ? 4.1
        : 2.6
    const cpuClockGhz = round1(clamp(baseClock + wave(tick + 2, isStressing ? 0.2 : 0.45), 1.1, profile.cpu.boostClockGhz))

    const baseCpuTemp = isStressing
      ? isUltrabook
        ? 95
        : isDesktop
          ? 74
          : 82
      : isDesktop
        ? 44
        : isUltrabook
          ? 56
          : 46
    const cpuTemp = Math.round(clamp(baseCpuTemp + wave(tick + 1, isStressing ? 2.5 : 3.5), 32, 99))

    const baseCpuPower = isStressing
      ? isDesktop
        ? 108
        : isUltrabook
          ? 27
          : 34
      : isDesktop
        ? 34
        : 12
    const cpuPower = round1(clamp(baseCpuPower + wave(tick + 4, isStressing ? 4 : 3.5), 5, 160))

    const baseGpuUsage = isStressing ? (hasDiscrete ? 84 : 38) : isDesktop ? 9 : 11
    const gpuUsagePct = Math.round(clamp(baseGpuUsage + wave(tick + 3, 6), 2, 100))

    const gpuTemp = hasDiscrete
      ? Math.round(clamp((isStressing ? 68 : 39) + wave(tick + 5, 2.5), 30, 88))
      : sensorMode === 'deep'
        ? Math.round(cpuTemp - 4)
        : null

    const gpuPower = hasDiscrete
      ? round1(clamp((isStressing ? 265 : 28) + wave(tick + 6, 9), 15, 340))
      : null

    const memBaseRatio = isDesktop ? 0.31 : isUltrabook ? 0.64 : 0.42
    const memoryUsagePct = Math.round(clamp(memBaseRatio * 100 + wave(tick + 7, 2.5), 18, 95))
    const memoryUsedGb = round1((profile.memory.totalGb * memoryUsagePct) / 100)

    const fanRpm =
      sensorMode === 'deep'
        ? Math.round(clamp((isStressing ? (isUltrabook ? 4650 : 1850) : isDesktop ? 820 : 1950) + wave(tick, 140), 0, 5200))
        : null

    return {
      timestamp: Date.now(),
      cpuTempC: sensorMode === 'deep' ? cpuTemp : null,
      cpuClockGhz,
      cpuUsagePct,
      cpuPowerW: sensorMode === 'deep' ? cpuPower : null,
      gpuTempC: gpuTemp,
      gpuPowerW: gpuPower,
      gpuUsagePct,
      memoryUsedGb,
      memoryUsagePct,
      fanRpm,
    }
  }

  evaluateStressSnapshot(
    profile: HardwareProfile,
    sensorMode: SensorAccessMode,
    elapsedSec: number,
    durationSec: number,
  ): StressTestSnapshot {
    const isUltrabook = profile.id === 'laptop-ultrabook'
    const isDesktop = profile.category === 'desktop'
    const done = elapsedSec >= durationSec

    if (elapsedSec === 0) {
      return {
        running: false,
        elapsedSec: 0,
        durationSec,
        peakCpuTempC: null,
        peakGpuTempC: null,
        throttledDetected: false,
        minSustainedClockGhz: null,
        verdict: 'idle',
        verdictTitle: '尚未执行散热压测',
        verdictDetail: '通过 30 秒高负载采样，观察台式机或笔记本的峰值温度与持续频率表现。',
      }
    }

    const peakCpuTempC = sensorMode === 'deep' ? (isUltrabook ? 96 : isDesktop ? 75 : 83) : null
    const peakGpuTempC =
      profile.gpus.some((g) => g.kind === 'discrete')
        ? 69
        : sensorMode === 'deep'
          ? isUltrabook
            ? 88
            : 76
          : null
    const minSustainedClockGhz = isUltrabook ? 2.1 : isDesktop ? 4.85 : 3.45

    if (!done) {
      return {
        running: true,
        elapsedSec,
        durationSec,
        peakCpuTempC,
        peakGpuTempC,
        throttledDetected: false,
        minSustainedClockGhz,
        verdict: 'running',
        verdictTitle: '正在持续施压并观察频率稳定性…',
        verdictDetail: `已完成 ${elapsedSec} / ${durationSec} 秒，结束后自动汇总峰值数据。`,
      }
    }

    if (isUltrabook) {
      return {
        running: false,
        elapsedSec: durationSec,
        durationSec,
        peakCpuTempC,
        peakGpuTempC,
        throttledDetected: true,
        minSustainedClockGhz,
        verdict: 'throttled',
        verdictTitle: '观测到持续降频现象',
        verdictDetail:
          sensorMode === 'deep'
            ? '峰值温度达到 96°C，持续主频回落至 2.10 GHz。'
            : '基础模式下未读取温度，持续负载主频回落至 2.10 GHz。',
      }
    }

    return {
      running: false,
      elapsedSec: durationSec,
      durationSec,
      peakCpuTempC,
      peakGpuTempC,
      throttledDetected: false,
      minSustainedClockGhz,
      verdict: 'healthy',
      verdictTitle: '持续频率稳定，未见明显降频',
      verdictDetail:
        sensorMode === 'deep'
          ? `峰值温度为 ${peakCpuTempC}°C，持续主频保持在 ${minSustainedClockGhz.toFixed(2)} GHz 以上。`
          : `持续主频保持在 ${minSustainedClockGhz.toFixed(2)} GHz 以上（开启深度传感可记录温度）。`,
    }
  }

  exportMarkdown(
    profile: HardwareProfile,
    benchmark?: BenchmarkResult | null,
  ): string {
    const primaryGpu = profile.gpus.find((g) => g.isPrimaryDisplay) ?? profile.gpus[0]
    const primaryDisp = profile.displays.find((d) => d.isPrimary) ?? profile.displays[0]
    const lines = [
      `# ${profile.displayName} — X-Spec（窗明几净）硬件报告`,
      '',
      `- 设备形态：${profile.category === 'laptop' ? '笔记本' : '台式机'}`,
      `- ${profile.identity.sourceLabel}：${profile.identity.brand} ${profile.identity.model} (${profile.identity.skuOrSpec})`,
      `- 采集时间：${profile.collectedAt}`,
      `- 系统：${profile.os.name} ${profile.os.edition} (Build ${profile.os.build})`,
      '',
      '## 核心配置',
      '',
      `| 组件 | 规格 |`,
      `| :--- | :--- |`,
      `| CPU | ${profile.cpu.model} (${profile.cpu.physicalCores}C/${profile.cpu.logicalThreads}T) |`,
      `| GPU | ${primaryGpu.model} (${primaryGpu.kind === 'discrete' ? `${primaryGpu.vramGb} GB ${primaryGpu.vramType}` : primaryGpu.vramType}) |`,
      `| 内存 | ${profile.memory.totalGb} GB ${profile.memory.type}-${profile.memory.currentSpeedMt} (${profile.memory.channelMode === 'dual' ? '双通道' : '单通道'}) |`,
      `| 存储 | ${profile.storage.map((s) => `${s.model} (${s.capacityGb}GB, ${s.pcieCurrent}, 寿命 ${s.healthPercent}%, ${s.powerOnHours}h)`).join('；')} |`,
      `| 显示器 | ${primaryDisp.resolution} @ ${primaryDisp.currentRefreshHz}Hz (${primaryDisp.panelType}) |`,
      `| 主板 | ${profile.motherboard.manufacturer} ${profile.motherboard.model} (BIOS ${profile.motherboard.biosVersion}) |`,
    ]

    if (profile.battery?.present) {
      lines.push(
        `| 电池 | ${profile.battery.healthPercent}% (${profile.battery.fullChargeCapacityWh}/${profile.battery.designCapacityWh} Wh, ${profile.battery.cycleCount} 循环) |`,
      )
    }

    lines.push(
      '',
      '## 扩展与连接',
      '',
      `- 内存形态：${profile.expansion.memoryFormFactor} · 空槽 ${profile.expansion.freeMemorySlots}`,
      `- M.2 盘位：${profile.expansion.m2SpecNote}${profile.category === 'desktop' ? ` · 空余 PCIe：${profile.expansion.freePcieSlots}` : ''}`,
      `- 网卡：${profile.expansion.networkAdapter}`,
      `- 音频：${profile.expansion.audioCodec}`,
    )

    if (benchmark) {
      lines.push(
        '',
        `## 快速跑分摘要（${benchmark.algorithmVersion}）`,
        '',
        `- 综合总分：**${benchmark.totalScore.toLocaleString('en-US')}**（${benchmark.tier} · ${benchmark.tierLabel}）`,
        `- 定位：${benchmark.positioningLabel}`,
        ...benchmark.subScores.map((s) => `- ${s.label}：**${s.score.toLocaleString('en-US')}**（${s.primaryMetric} · ${s.secondaryMetric}）`),
      )
    }

    return lines.join('\n')
  }
}
