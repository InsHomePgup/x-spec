import type { Severity } from './hardware'

export type DiagnosticCategory = 'memory' | 'storage' | 'battery' | 'display' | 'gpu'

export interface DiagnosticIssue {
  id: string
  category: DiagnosticCategory
  severity: Exclude<Severity, 'healthy'>
  title: string
  detail: string
  metricBadge: string
  recommendation: string
}

export interface HealthSummary {
  score: number
  status: Severity
  headline: string
  issueCount: number
  criticalCount: number
  warningCount: number
  infoCount: number
  issues: DiagnosticIssue[]
}
