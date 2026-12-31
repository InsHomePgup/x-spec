import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import {
  MockHardwareProvider,
  type BenchmarkProgress,
  type BenchmarkResult,
  type HardwareProfile,
  type HealthSummary,
  type MockScenarioId,
  type SensorAccessMode,
  type StressTestSnapshot,
  type VitalsSample,
} from '@speclens/contracts'

const MAX_HISTORY = 36
const STRESS_DURATION_SEC = 30

export type AppTab = 'overview' | 'details' | 'benchmark' | 'vitals'
export type ViewportPreset = 'standard' | 'compact' | 'full'

const provider = new MockHardwareProvider()

export function useSpecLens() {
  const activeTab = ref<AppTab>('overview')
  const scenarioId = ref<MockScenarioId>('used-laptop')
  const viewportPreset = ref<ViewportPreset>('standard')
  const sensorMode = ref<SensorAccessMode>('deep')

  const scanning = ref(false)
  const profile = ref<HardwareProfile | null>(null)
  const health = ref<HealthSummary | null>(null)
  const benchmarkResult = ref<BenchmarkResult | null>(null)
  const benchmarkProgress = ref<BenchmarkProgress>({
    running: false,
    stageKey: null,
    stageLabel: '待测试',
    stageIndex: 0,
    totalStages: 5,
    percent: 0,
  })

  const vitalsHistory = ref<VitalsSample[]>([])
  const stressElapsed = ref(0)
  const stressRunning = ref(false)
  const toastMessage = ref<string | null>(null)

  let tickCounter = 0
  let vitalsTimer: number | null = null
  let toastTimer: number | null = null

  const latestVitals = computed<VitalsSample | null>(() => {
    const arr = vitalsHistory.value
    return arr.length > 0 ? arr[arr.length - 1] : null
  })

  const stressSnapshot = computed<StressTestSnapshot>(() => {
    if (!profile.value) {
      return {
        running: false,
        elapsedSec: 0,
        durationSec: STRESS_DURATION_SEC,
        peakCpuTempC: null,
        peakGpuTempC: null,
        throttledDetected: false,
        minSustainedClockGhz: null,
        verdict: 'idle',
        verdictTitle: '等待采集完成',
        verdictDetail: '',
      }
    }
    return provider.evaluateStressSnapshot(
      profile.value,
      sensorMode.value,
      stressElapsed.value,
      STRESS_DURATION_SEC,
    )
  })

  function showToast(msg: string) {
    toastMessage.value = msg
    if (toastTimer !== null) window.clearTimeout(toastTimer)
    toastTimer = window.setTimeout(() => {
      toastMessage.value = null
    }, 2400)
  }

  function seedVitals(target: HardwareProfile) {
    const seeded: VitalsSample[] = []
    for (let i = 0; i < 20; i++) {
      tickCounter += 1
      seeded.push(provider.sampleVitals(target, sensorMode.value, tickCounter, false))
    }
    vitalsHistory.value = seeded
  }

  async function loadScenario(id: MockScenarioId) {
    if (benchmarkProgress.value.running) return
    scenarioId.value = id
    stressRunning.value = false
    stressElapsed.value = 0
    scanning.value = true
    const nextProfile = await provider.getProfile(id)
    profile.value = nextProfile
    health.value = provider.runDiagnostics(nextProfile)
    benchmarkResult.value = provider.getBaselineBenchmark(nextProfile.id)
    seedVitals(nextProfile)
    scanning.value = false
  }

  async function rescan() {
    await loadScenario(scenarioId.value)
    showToast('已完成整机规格与健康体检刷新')
  }

  function setSensorMode(mode: SensorAccessMode) {
    sensorMode.value = mode
    if (profile.value) {
      seedVitals(profile.value)
    }
    showToast(mode === 'deep' ? '已切换至深度传感模式（PawnIO 模拟）' : '已切换至基础无驱动模式')
  }

  async function startBenchmark() {
    if (!profile.value || benchmarkProgress.value.running) return
    const result = await provider.runBenchmark(profile.value.id, (progress) => {
      benchmarkProgress.value = progress
    })
    benchmarkResult.value = result
    showToast(`快速跑分完成：综合 ${result.compositeScore} 分`)
  }

  function startStressTest() {
    if (stressRunning.value) return
    stressElapsed.value = 0
    stressRunning.value = true
    showToast('已开始 30 秒极速散热压测')
  }

  function stopStressTest() {
    if (!stressRunning.value) return
    stressRunning.value = false
    showToast('已停止散热压测')
  }

  function getMarkdownReport(): string {
    if (!profile.value || !health.value) return ''
    return provider.exportMarkdown(profile.value, health.value, benchmarkResult.value)
  }

  onMounted(() => {
    void loadScenario(scenarioId.value)
    vitalsTimer = window.setInterval(() => {
      if (!profile.value) return
      tickCounter += 1
      if (stressRunning.value) {
        stressElapsed.value = Math.min(STRESS_DURATION_SEC, stressElapsed.value + 1)
        if (stressElapsed.value >= STRESS_DURATION_SEC) {
          stressRunning.value = false
          showToast('30 秒散热压测已完成，请查看结论')
        }
      }
      const next = provider.sampleVitals(
        profile.value,
        sensorMode.value,
        tickCounter,
        stressRunning.value,
      )
      vitalsHistory.value = [...vitalsHistory.value.slice(-(MAX_HISTORY - 1)), next]
    }, 1000)
  })

  onBeforeUnmount(() => {
    if (vitalsTimer !== null) window.clearInterval(vitalsTimer)
    if (toastTimer !== null) window.clearTimeout(toastTimer)
  })

  return {
    activeTab,
    scenarioId,
    viewportPreset,
    sensorMode,
    scanning,
    profile,
    health,
    benchmarkResult,
    benchmarkProgress,
    vitalsHistory,
    latestVitals,
    stressSnapshot,
    stressRunning,
    toastMessage,
    loadScenario,
    rescan,
    setSensorMode,
    startBenchmark,
    startStressTest,
    stopStressTest,
    getMarkdownReport,
    showToast,
  }
}
