import { ref, watchEffect } from 'vue'

export type ThemeMode = 'light' | 'dark'

const theme = ref<ThemeMode>('light')

export function useTheme() {
  watchEffect(() => {
    const root = document.documentElement
    root.classList.toggle('dark', theme.value === 'dark')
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
