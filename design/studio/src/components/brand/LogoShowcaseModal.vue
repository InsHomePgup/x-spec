<script setup lang="ts">
import { Check, X } from 'lucide-vue-next'
import { BRAND_PRESETS, type BrandPresetId } from '../../composables/useBrandPreset'
import BrandLogo from './BrandLogo.vue'

defineProps<{
  open: boolean
  activePreset: BrandPresetId
}>()

const emit = defineEmits<{
  close: []
  select: [id: BrandPresetId]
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
        class="flex w-full max-w-[700px] flex-col overflow-hidden rounded-2xl border shadow-2xl"
        style="background: var(--xs-surface); border-color: var(--xs-border)"
      >
        <div
          class="flex items-center justify-between border-b px-5 py-3.5"
          style="border-color: var(--xs-border)"
        >
          <div>
            <h3 class="text-[14px] font-semibold" style="color: var(--xs-text)">X-Spec · 窗明几净 Logo 与主色方案</h3>
            <p class="text-[11.5px]" style="color: var(--xs-text-muted)">点击任意卡片即可实时切换全站 Logo 与主色调</p>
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

        <div class="grid grid-cols-2 gap-3.5 p-5" style="background: var(--xs-bg)">
          <button
            v-for="preset in BRAND_PRESETS"
            :key="preset.id"
            type="button"
            class="flex cursor-pointer flex-col rounded-xl border p-4 text-left transition-all"
            :style="
              activePreset === preset.id
                ? { background: 'var(--xs-surface)', borderColor: 'var(--xs-accent)', boxShadow: '0 0 0 1px var(--xs-accent)' }
                : { background: 'var(--xs-surface)', borderColor: 'var(--xs-border)' }
            "
            @click="emit('select', preset.id)"
          >
            <div class="flex items-start justify-between gap-3">
              <div class="flex items-center gap-3">
                <BrandLogo :preset="preset.id" :size="56" />
                <div>
                  <div class="flex items-center gap-1.5">
                    <span class="text-[13.5px] font-semibold" style="color: var(--xs-text)">{{ preset.name }}</span>
                    <span
                      v-if="activePreset === preset.id"
                      class="inline-flex h-4 w-4 items-center justify-center rounded-full"
                      style="background: var(--xs-accent); color: var(--xs-on-accent, #ffffff)"
                    >
                      <Check class="h-2.5 w-2.5" />
                    </span>
                  </div>
                  <p class="mt-0.5 text-[11px]" style="color: var(--xs-text-muted)">{{ preset.tagline }}</p>
                  <div class="mt-2 flex items-center gap-1.5">
                    <span class="h-3 w-3 rounded-full border border-black/10" :style="{ background: preset.light.accent }" title="浅色主色" />
                    <span class="h-3 w-3 rounded-full border border-black/10" :style="{ background: preset.dark.accent }" title="深色主色" />
                    <span class="font-mono-num text-[10px]" style="color: var(--xs-text-muted)">{{ preset.light.accent.toUpperCase() }}</span>
                  </div>
                </div>
              </div>
            </div>

            <p class="mt-3 text-[11.5px] leading-relaxed" style="color: var(--xs-text-secondary)">
              {{ preset.rationale }}
            </p>

            <!-- Multi-size preview strip on Light & Dark chips -->
            <div class="mt-3 grid grid-cols-2 gap-2">
              <div class="flex items-center justify-between rounded-lg border px-2.5 py-2" style="background: #f8f9fb; border-color: #e4e7ec">
                <div class="flex items-center gap-2">
                  <BrandLogo :preset="preset.id" :size="24" />
                  <BrandLogo :preset="preset.id" :size="16" />
                </div>
                <span class="text-[10px]" style="color: #667085">浅色</span>
              </div>
              <div class="flex items-center justify-between rounded-lg border px-2.5 py-2" style="background: #0c0e12; border-color: #252a35">
                <div class="flex items-center gap-2">
                  <BrandLogo :preset="preset.id" :size="24" />
                  <BrandLogo :preset="preset.id" :size="16" />
                </div>
                <span class="text-[10px]" style="color: #94a3b8">深色</span>
              </div>
            </div>
          </button>
        </div>
      </div>
    </div>
  </Teleport>
</template>
