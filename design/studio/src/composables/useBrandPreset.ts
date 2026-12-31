import { computed, ref, watchEffect } from 'vue'
import { useTheme } from './useTheme'

export type BrandPresetId = 'xray-blue' | 'graphite-lens' | 'silicon-teal' | 'pure-mono'

export interface PaletteTokens {
  accent: string
  accentHover: string
  accentSoft: string
  accentBorder: string
}

export interface BrandPreset {
  id: BrandPresetId
  name: string
  tagline: string
  rationale: string
  light: PaletteTokens
  dark: PaletteTokens
  exportAccent: string
}

export const BRAND_PRESETS: BrandPreset[] = [
  {
    id: 'xray-blue',
    name: '青蓝 X 光',
    tagline: '光学透视 · 窗格',
    rationale: '深海蓝底配合四格窗框与 X 射线斜角透光线，呼应 X-Spec 与“窗明几净”。',
    light: {
      accent: '#0284c7',
      accentHover: '#0369a1',
      accentSoft: '#f0f9ff',
      accentBorder: '#bae6fd',
    },
    dark: {
      accent: '#38bdf8',
      accentHover: '#7dd3fc',
      accentSoft: 'rgba(14, 165, 233, 0.14)',
      accentBorder: 'rgba(56, 189, 248, 0.34)',
    },
    exportAccent: '#38bdf8',
  },
  {
    id: 'graphite-lens',
    name: '冷冽石墨',
    tagline: '徕卡感 · 光学框',
    rationale: '哑光石墨底与四角取景框，克制的冰蓝扫描点缀，精密硬件仪器气质。',
    light: {
      accent: '#1e293b',
      accentHover: '#0f172a',
      accentSoft: '#f1f5f9',
      accentBorder: '#cbd5e1',
    },
    dark: {
      accent: '#e2e8f0',
      accentHover: '#f8fafc',
      accentSoft: 'rgba(148, 163, 184, 0.16)',
      accentBorder: 'rgba(203, 213, 225, 0.32)',
    },
    exportAccent: '#38bdf8',
  },
  {
    id: 'silicon-teal',
    name: '钛青芯片',
    tagline: '硅片 · 十字准星',
    rationale: '建筑级深青配色避开烂大街蓝紫，斜切芯片框内嵌几何 X 与核心方块。',
    light: {
      accent: '#0f766e',
      accentHover: '#115e59',
      accentSoft: '#f0fdfa',
      accentBorder: '#99f6e4',
    },
    dark: {
      accent: '#2dd4bf',
      accentHover: '#5eead4',
      accentSoft: 'rgba(20, 184, 166, 0.14)',
      accentBorder: 'rgba(45, 212, 191, 0.34)',
    },
    exportAccent: '#2dd4bf',
  },
  {
    id: 'pure-mono',
    name: '极简黑白',
    tagline: '玻璃棱镜 · 零彩色',
    rationale: '纯粹黑白灰与双层半透明斜交玻璃片，最极致克制的“窗明几净”。',
    light: {
      accent: '#18181b',
      accentHover: '#27272a',
      accentSoft: '#f4f4f5',
      accentBorder: '#d4d4d8',
    },
    dark: {
      accent: '#f4f4f5',
      accentHover: '#ffffff',
      accentSoft: 'rgba(244, 244, 245, 0.12)',
      accentBorder: 'rgba(244, 244, 245, 0.28)',
    },
    exportAccent: '#e4e4e7',
  },
]

const STORAGE_KEY = 'x-spec-brand-preset'

function readInitialPreset(): BrandPresetId {
  try {
    const saved = localStorage.getItem(STORAGE_KEY)
    if (saved && BRAND_PRESETS.some((p) => p.id === saved)) {
      return saved as BrandPresetId
    }
  } catch {
    // ignore storage errors
  }
  return 'xray-blue'
}

const brandPresetId = ref<BrandPresetId>(readInitialPreset())

export function useBrandPreset() {
  const { theme } = useTheme()

  const activePreset = computed<BrandPreset>(
    () => BRAND_PRESETS.find((p) => p.id === brandPresetId.value) ?? BRAND_PRESETS[0],
  )

  watchEffect(() => {
    const tokens = theme.value === 'dark' ? activePreset.value.dark : activePreset.value.light
    const style = document.documentElement.style
    style.setProperty('--xs-accent', tokens.accent)
    style.setProperty('--xs-accent-hover', tokens.accentHover)
    style.setProperty('--xs-accent-soft', tokens.accentSoft)
    style.setProperty('--xs-accent-border', tokens.accentBorder)
    // Ensure primary solid buttons maintain crisp foreground contrast
    const onAccent =
      theme.value === 'dark' && (activePreset.value.id === 'graphite-lens' || activePreset.value.id === 'pure-mono')
        ? '#0f172a'
        : '#ffffff'
    style.setProperty('--xs-on-accent', onAccent)
  })

  function setBrandPreset(id: BrandPresetId) {
    brandPresetId.value = id
    try {
      localStorage.setItem(STORAGE_KEY, id)
    } catch {
      // ignore storage errors
    }
  }

  return {
    brandPresetId,
    activePreset,
    setBrandPreset,
  }
}
