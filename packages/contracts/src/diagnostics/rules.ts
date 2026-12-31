import type { DiagnosticIssue, HealthSummary } from '../types/diagnostics'
import type { HardwareProfile, Severity } from '../types/hardware'

const PENALTY: Record<Exclude<Severity, 'healthy'>, number> = {
  critical: 18,
  warning: 9,
  info: 3,
}

function parsePcieRank(link: string): { gen: number; width: number } | null {
  const match = /PCIe\s*(\d+(?:\.\d+)?)\s*x(\d+)/i.exec(link)
  if (!match) return null
  return { gen: Number(match[1]), width: Number(match[2]) }
}

function isPcieDowngraded(current: string, max: string): boolean {
  const cur = parsePcieRank(current)
  const cap = parsePcieRank(max)
  if (!cur || !cap) return false
  return cur.gen < cap.gen || cur.width < cap.width
}

export function evaluateHardwareHealth(profile: HardwareProfile): HealthSummary {
  const issues: DiagnosticIssue[] = []

  // Memory channel check
  if (
    !profile.memory.soldered &&
    profile.memory.channelMode === 'single' &&
    profile.memory.slotsUsed < profile.memory.slotsTotal
  ) {
    issues.push({
      id: 'ram-single-channel',
      category: 'memory',
      severity: 'warning',
      title: '内存运行在单通道模式',
      detail: `当前仅占用 ${profile.memory.slotsUsed}/${profile.memory.slotsTotal} 个插槽，内存带宽未发挥完整性能。`,
      metricBadge: '单通道',
      recommendation: '加装同规格内存条组成双通道，可明显提升核显与多任务带宽表现。',
    })
  }

  // Memory XMP/EXPO check
  if (
    !profile.memory.soldered &&
    profile.memory.xmpOrExpoEnabled === false &&
    profile.memory.currentSpeedMt < profile.memory.ratedSpeedMt * 0.9
  ) {
    issues.push({
      id: 'ram-xmp-disabled',
      category: 'memory',
      severity: 'warning',
      title: '内存未达到标称频率',
      detail: `当前运行频率 ${profile.memory.currentSpeedMt} MT/s，低于内存标称 ${profile.memory.ratedSpeedMt} MT/s。`,
      metricBadge: `${profile.memory.currentSpeedMt} / ${profile.memory.ratedSpeedMt} MT/s`,
      recommendation: '重启进入 BIOS 开启 XMP / EXPO 配置文件即可恢复标称速率。',
    })
  }

  // Storage checks
  for (const drive of profile.storage) {
    if (drive.interfaceType === 'NVMe' && isPcieDowngraded(drive.pcieCurrent, drive.pcieMax)) {
      issues.push({
        id: `storage-pcie-${drive.model}`,
        category: 'storage',
        severity: 'warning',
        title: `硬盘 PCIe 链路降速`,
        detail: `${drive.model} 当前工作在 ${drive.pcieCurrent}（硬件支持 ${drive.pcieMax}）。`,
        metricBadge: `${drive.pcieCurrent} → ${drive.pcieMax}`,
        recommendation: '检查 M.2 插槽是否共享通道，或尝试重新插拔与更新主板 BIOS。',
      })
    }

    if (drive.healthPercent < 85) {
      const severity = drive.healthPercent < 70 ? 'critical' : 'warning'
      issues.push({
        id: `storage-health-${drive.model}`,
        category: 'storage',
        severity,
        title: '硬盘健康度偏低',
        detail: `${drive.model} SMART 剩余寿命为 ${drive.healthPercent}%，累计写入 ${drive.totalBytesWrittenTb} TB。`,
        metricBadge: `健康 ${drive.healthPercent}%`,
        recommendation: '建议提前备份重要数据，并关注后续写入量与坏块增长情况。',
      })
    }

    if (drive.powerOnHours >= 3500) {
      issues.push({
        id: `storage-poh-${drive.model}`,
        category: 'storage',
        severity: 'info',
        title: '硬盘累计通电时间较长',
        detail: `${drive.model} 已通电 ${drive.powerOnHours.toLocaleString('en-US')} 小时。`,
        metricBadge: `${drive.powerOnHours.toLocaleString('en-US')} h`,
        recommendation: '如为二手购入设备，请结合健康度与购买时间综合评估剩余寿命。',
      })
    }
  }

  // GPU PCIe check
  for (const gpu of profile.gpus) {
    if (gpu.kind === 'discrete' && isPcieDowngraded(gpu.pcieCurrent, gpu.pcieMax)) {
      issues.push({
        id: `gpu-pcie-${gpu.model}`,
        category: 'gpu',
        severity: 'warning',
        title: '独立显卡未运行在满速通道',
        detail: `${gpu.model} 当前链路 ${gpu.pcieCurrent}（支持 ${gpu.pcieMax}）。`,
        metricBadge: gpu.pcieCurrent,
        recommendation: '确认显卡安装在直连 CPU 的主 PCIe 插槽，或检查 BIOS 通道拆分设置。',
      })
    }
  }

  // Battery check
  if (profile.battery?.present) {
    if (profile.battery.healthPercent < 80 || profile.battery.cycleCount >= 400) {
      const severity = profile.battery.healthPercent < 70 ? 'critical' : 'warning'
      issues.push({
        id: 'battery-wear',
        category: 'battery',
        severity,
        title: '电池损耗明显',
        detail: `满充容量 ${profile.battery.fullChargeCapacityWh} Wh / 设计 ${profile.battery.designCapacityWh} Wh，已完成 ${profile.battery.cycleCount} 次循环。`,
        metricBadge: `健康 ${profile.battery.healthPercent}%`,
        recommendation: '不插电续航会明显缩短，建议在二手验机或长期离电使用前评估换电成本。',
      })
    }
  }

  // Display refresh rate check
  for (const disp of profile.displays) {
    if (disp.currentRefreshHz < disp.maxRefreshHz) {
      issues.push({
        id: `display-hz-${disp.name}`,
        category: 'display',
        severity: 'warning',
        title: '显示器未开启最高刷新率',
        detail: `${disp.name} 当前为 ${disp.currentRefreshHz} Hz，面板支持最高 ${disp.maxRefreshHz} Hz。`,
        metricBadge: `${disp.currentRefreshHz} / ${disp.maxRefreshHz} Hz`,
        recommendation: '前往 Windows「设置 → 系统 → 屏幕 → 高级显示设置」切换至最高刷新率。',
      })
    }
  }

  const criticalCount = issues.filter((i) => i.severity === 'critical').length
  const warningCount = issues.filter((i) => i.severity === 'warning').length
  const infoCount = issues.filter((i) => i.severity === 'info').length

  const rawScore = issues.reduce((acc, issue) => acc - PENALTY[issue.severity], 100)
  const score = Math.max(35, rawScore)

  let status: Severity = 'healthy'
  let headline = '核心硬件配置均衡，未发现明显隐患'
  if (criticalCount > 0) {
    status = 'critical'
    headline = `发现 ${issues.length} 项需关注问题，包含 ${criticalCount} 项高风险提示`
  } else if (warningCount > 0) {
    status = 'warning'
    headline = `发现 ${warningCount} 项性能或健康隐患，建议按提示排查`
  } else if (infoCount > 0) {
    status = 'info'
    headline = `整体状态良好，有 ${infoCount} 条常规验机提示`
  }

  return {
    score,
    status,
    headline,
    issueCount: issues.length,
    criticalCount,
    warningCount,
    infoCount,
    issues,
  }
}
