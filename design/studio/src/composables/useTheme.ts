import { ref, watchEffect } from 'vue'

export type ThemeMode = 'light' | 'dark'

const STORAGE_KEY = 'x-spec-theme'

function readInitialTheme(): ThemeMode {
  try {
    const saved = localStorage.getItem(STORAGE_KEY)
    if (saved === 'light' || saved === 'dark') return saved
  } catch {
    // ignore storage errors
  }
  return 'light'
}

const theme = ref<ThemeMode>(readInitialTheme())

export function useTheme() {
  watchEffect(() => {
    document.documentElement.classList.toggle('dark', theme.value === 'dark')
    try {
      localStorage.setItem(STORAGE_KEY, theme.value)
    } catch {
      // ignore storage errors
    }
  })

  function toggleTheme() {
    theme.value = theme.value === 'light' ? 'dark' : 'light'
  }

  function setTheme(next: ThemeMode) {
    theme.value = next
  }

  return {
    theme,
    toggleTheme,
    setTheme,
  }
}
