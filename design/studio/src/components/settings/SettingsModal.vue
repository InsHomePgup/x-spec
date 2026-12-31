<script setup lang="ts">
import type { SensorAccessMode } from '@x-spec/contracts'
import { Check, Moon, ShieldCheck, ShieldOff, Sun, X } from 'lucide-vue-next'
import { BRAND_PRESETS, type BrandPresetId } from '../../composables/useBrandPreset'
import type { ThemeMode } from '../../composables/useTheme'
import BrandLogo from '../brand/BrandLogo.vue'

defineProps<{
  open: boolean
  theme: ThemeMode
  brandPreset: BrandPresetId
  sensorMode: SensorAccessMode
}>()

const emit = defineEmits<{
  close: []
  'update:theme': [mode: ThemeMode]
  'update:brand': [id: BrandPresetId]
  'update:sensor': [mode: SensorAccessMode]
}>()
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-50 flex items-center justify-center bg-black/50 p-4 backdrop-blur-[2px]"
      @click.self="emit('close')"
    >
      <div
        class="flex w-full max-w-[640px] flex-col overflow-hidden rounded-2xl border shadow-2xl"
        style="background: var(--xs-surface); border-color: var(--xs-border)"
      >
        <div
          class="flex items-center justify-between border-b px-5 py-3.5"
          style="border-color: var(--xs-border)"
        >
          <div>
            <h3 class="text-[14px] font-semibold" style="color: var(--xs-text)">设置</h3>
            <p class="text-[11.5px]" style="color: var(--xs-text-muted)">自定义外观、应用图标、主色调与硬件传感模式</p>
          </div>
          <button
            type="button"
            class="cursor-pointer rounded-lg p-1.5 transition-colors hover:opacity-75"
            style="color: var(--xs-text-muted)"
            @click="emit('close')"
          >
            <X class="h-4 w-4" />
          </button>
        </div>

        <div class="space-y-4 p-5" style="background: var(--xs-bg)">
          <!-- Appearance -->
          <section class="flex items-center justify-between gap-4 rounded-xl border px-4 py-3" style="background: var(--xs-surface); border-color: var(--xs-border)">
            <div>
              <p class="text-[12.5px] font-semibold" style="color: var(--xs-text)">外观模式</p>
              <p class="text-[11px]" style="color: var(--xs-text-muted)">选择浅色或深色界面</p>
            </div>
            <div class="flex items-center gap-1 rounded-lg p-0.5 text-[12px]" style="background: var(--xs-surface-muted)">
              <button
                type="button"
                class="inline-flex cursor-pointer items-center gap-1.5 rounded-md px-3 py-1 font-medium transition-all"
                :style="
                  theme === 'light'
                    ? { background: 'var(--xs-surface)', color: 'var(--xs-text)', boxShadow: '0 1px 2px rgba(0,0,0,0.08)' }
                    : { color: 'var(--xs-text-muted)' }
                "
                @click="emit('update:theme', 'light')"
              >
                <Sun class="h-3.5 w-3.5" /> 浅色
              </button>
              <button
                type="button"
                class="inline-flex cursor-pointer items-center gap-1.5 rounded-md px-3 py-1 font-medium transition-all"
                :style="
                  theme === 'dark'
                    ? { background: 'var(--xs-surface)', color: 'var(--xs-text)', boxShadow: '0 1px 2px rgba(0,0,0,0.2)' }
                    : { color: 'var(--xs-text-muted)' }
                "
                @click="emit('update:theme', 'dark')"
              >
                <Moon class="h-3.5 w-3.5" /> 深色
              </button>
            </div>
          </section>

          <!-- App Icon & Accent -->
          <section>
            <div class="mb-2 flex items-center justify-between px-0.5">
              <p class="text-[12px] font-semibold" style="color: var(--xs-text-secondary)">应用图标与主色调</p>
              <span class="text-[11px]" style="color: var(--xs-text-muted)">实时生效并自动保存</span>
            </div>
            <div class="grid grid-cols-2 gap-2.5">
              <button
                v-for="preset in BRAND_PRESETS"
                :key="preset.id"
                type="button"
                class="flex cursor-pointer items-start gap-3 rounded-xl border p-3 text-left transition-all"
                :style="
                  brandPreset === preset.id
                    ? { background: 'var(--xs-surface)', borderColor: 'var(--xs-accent)', boxShadow: '0 0 0 1px var(--xs-accent)' }
                    : { background: 'var(--xs-surface)', borderColor: 'var(--xs-border)' }
                "
                @click="emit('update:brand', preset.id)"
              >
                <div class="flex shrink-0 flex-col items-center gap-1.5">
                  <BrandLogo :preset="preset.id" :size="44" />
                  <BrandLogo :preset="preset.id" :size="16" />
                </div>
                <div class="min-w-0 flex-1">
                  <div class="flex items-center justify-between gap-2">
                    <span class="truncate text-[12.5px] font-semibold" style="color: var(--xs-text)">{{ preset.name }}</span>
                    <span
                      v-if="brandPreset === preset.id"
                      class="inline-flex h-4 w-4 shrink-0 items-center justify-center rounded-full"
                      style="background: var(--xs-accent); color: var(--xs-on-accent, #ffffff)"
                    >
                      <Check class="h-2.5 w-2.5" />
                    </span>
                  </div>
                  <p class="mt-0.5 text-[10.5px]" style="color: var(--xs-text-muted)">{{ preset.tagline }}</p>
                  <div class="mt-2 flex items-center gap-1.5">
                    <span class="h-2.5 w-2.5 rounded-full border border-black/10" :style="{ background: preset.light.accent }" />
                    <span class="h-2.5 w-2.5 rounded-full border border-black/10" :style="{ background: preset.dark.accent }" />
                    <span class="font-mono-num text-[10px]" style="color: var(--xs-text-muted)">{{ preset.light.accent.toUpperCase() }}</span>
                  </div>
                </div>
              </button>
            </div>
          </section>

          <!-- Sensor Access Mode -->
          <section class="flex items-center justify-between gap-4 rounded-xl border px-4 py-3" style="background: var(--xs-surface); border-color: var(--xs-border)">
            <div class="min-w-0">
              <p class="text-[12.5px] font-semibold" style="color: var(--xs-text)">硬件传感模式</p>
              <p class="truncate text-[11px]" style="color: var(--xs-text-muted)">
                {{ sensorMode === 'deep' ? '深度传感（PawnIO 签名驱动模拟）' : '默认无驱动基础模式，零拦截' }}
              </p>
            </div>
            <div class="flex shrink-0 items-center gap-1 rounded-lg p-0.5 text-[11.5px]" style="background: var(--xs-surface-muted)">
              <button
                type="button"
                class="inline-flex cursor-pointer items-center gap-1 rounded-md px-2.5 py-1 font-medium transition-all"
                :style="
                  sensorMode === 'basic'
                    ? { background: 'var(--xs-surface)', color: 'var(--xs-text)', boxShadow: '0 1px 2px rgba(0,0,0,0.08)' }
                    : { color: 'var(--xs-text-muted)' }
                "
                @click="emit('update:sensor', 'basic')"
              >
                <ShieldOff class="h-3.5 w-3.5" /> 基础
              </button>
              <button
                type="button"
                class="inline-flex cursor-pointer items-center gap-1 rounded-md px-2.5 py-1 font-medium transition-all"
                :style="
                  sensorMode === 'deep'
                    ? { background: 'var(--xs-surface)', color: 'var(--xs-text)', boxShadow: '0 1px 2px rgba(0,0,0,0.08)' }
                    : { color: 'var(--xs-text-muted)' }
                "
                @click="emit('update:sensor', 'deep')"
              >
                <ShieldCheck class="h-3.5 w-3.5" /> 深度
              </button>
            </div>
          </section>
        </div>

        <div
          class="flex items-center justify-between border-t px-5 py-2.5 text-[11px]"
          style="border-color: var(--xs-border); color: var(--xs-text-muted)"
        >
          <span>X-Spec · 窗明几净 v0.1.0</span>
          <span class="font-mono-num">MIT License · Zero Bloat</span>
        </div>
      </div>
    </div>
  </Teleport>
</template>
