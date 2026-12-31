<script setup lang="ts">
import { useId } from 'vue'
import type { BrandPresetId } from '../../composables/useBrandPreset'

withDefaults(
  defineProps<{
    preset: BrandPresetId
    size?: number
  }>(),
  { size: 28 },
)

const uid = useId()
</script>

<template>
  <!-- 1. X-Ray Blue: optical azure glass tile with subtle 4-pane window + X aperture -->
  <svg
    v-if="preset === 'xray-blue'"
    :width="size"
    :height="size"
    viewBox="0 0 64 64"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    class="shrink-0 select-none"
    aria-hidden="true"
  >
    <defs>
      <linearGradient :id="`${uid}-xb-bg`" x1="8" y1="6" x2="56" y2="58" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#0EA5E9" />
        <stop offset="100%" stop-color="#0C4A6E" />
      </linearGradient>
    </defs>
    <rect x="2" y="2" width="60" height="60" rx="16" :fill="`url(#${uid}-xb-bg)`" />
    <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="15.25" stroke="white" stroke-opacity="0.22" stroke-width="1.5" />
    <!-- subtle 4-pane window crosshair -->
    <path d="M32 13v38M13 32h38" stroke="white" stroke-opacity="0.22" stroke-width="2" stroke-linecap="round" />
    <!-- crisp optical X -->
    <path d="M20 20L44 44M44 20L20 44" stroke="white" stroke-width="5.2" stroke-linecap="round" />
    <!-- center lens ring -->
    <circle cx="32" cy="32" r="6" fill="#0C4A6E" stroke="#7DD3FC" stroke-width="2.6" />
  </svg>

  <!-- 2. Graphite Lens: matte carbon hardware tile with optical brackets + icy-blue dot -->
  <svg
    v-else-if="preset === 'graphite-lens'"
    :width="size"
    :height="size"
    viewBox="0 0 64 64"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    class="shrink-0 select-none"
    aria-hidden="true"
  >
    <defs>
      <linearGradient :id="`${uid}-gl-bg`" x1="6" y1="4" x2="58" y2="60" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#334155" />
        <stop offset="100%" stop-color="#0F172A" />
      </linearGradient>
    </defs>
    <rect x="2" y="2" width="60" height="60" rx="16" :fill="`url(#${uid}-gl-bg)`" />
    <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="15.25" stroke="white" stroke-opacity="0.14" stroke-width="1.5" />
    <!-- precision corner viewfinder brackets -->
    <path
      d="M14 22V17a3 3 0 0 1 3-3h5M42 14h5a3 3 0 0 1 3 3v5M50 42v5a3 3 0 0 1-3 3h-5M22 50h-5a3 3 0 0 1-3-3v-5"
      stroke="#94A3B8"
      stroke-width="2.4"
      stroke-linecap="round"
    />
    <!-- geometric X -->
    <path d="M22 22L42 42M42 22L22 42" stroke="#F8FAFC" stroke-width="5" stroke-linecap="round" />
    <!-- icy-blue optical dot -->
    <circle cx="32" cy="32" r="3.6" fill="#38BDF8" />
  </svg>

  <!-- 3. Silicon Teal: deep teal chamfered silicon die + sharp X + core square -->
  <svg
    v-else-if="preset === 'silicon-teal'"
    :width="size"
    :height="size"
    viewBox="0 0 64 64"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    class="shrink-0 select-none"
    aria-hidden="true"
  >
    <defs>
      <linearGradient :id="`${uid}-st-bg`" x1="8" y1="6" x2="56" y2="58" gradientUnits="userSpaceOnUse">
        <stop offset="0%" stop-color="#14B8A6" />
        <stop offset="100%" stop-color="#115E59" />
      </linearGradient>
    </defs>
    <rect x="2" y="2" width="60" height="60" rx="16" :fill="`url(#${uid}-st-bg)`" />
    <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="15.25" stroke="white" stroke-opacity="0.2" stroke-width="1.5" />
    <!-- chamfered silicon package frame -->
    <polygon
      points="19,12 45,12 52,19 52,45 45,52 19,52 12,45 12,19"
      stroke="white"
      stroke-opacity="0.34"
      stroke-width="2"
      stroke-linejoin="round"
    />
    <!-- crisp X -->
    <path d="M21 21L43 43M43 21L21 43" stroke="#FFFFFF" stroke-width="4.8" stroke-linecap="round" />
    <!-- core die square -->
    <rect x="27" y="27" width="10" height="10" rx="2.5" fill="#0F766E" stroke="#99F6E4" stroke-width="2.2" />
  </svg>

  <!-- 4. Pure Mono: architectural obsidian tile with overlapping frosted glass blades -->
  <svg
    v-else
    :width="size"
    :height="size"
    viewBox="0 0 64 64"
    fill="none"
    xmlns="http://www.w3.org/2000/svg"
    class="shrink-0 select-none"
    aria-hidden="true"
  >
    <rect x="2" y="2" width="60" height="60" rx="16" fill="#111214" />
    <rect x="2.75" y="2.75" width="58.5" height="58.5" rx="15.25" stroke="white" stroke-opacity="0.16" stroke-width="1.5" />
    <!-- translucent back blade -->
    <path
      d="M41.5 16.5L16.5 41.5L22.5 47.5L47.5 22.5L41.5 16.5Z"
      fill="white"
      fill-opacity="0.36"
    />
    <!-- crisp front blade -->
    <path
      d="M22.5 16.5L16.5 22.5L41.5 47.5L47.5 41.5L22.5 16.5Z"
      fill="white"
    />
    <!-- hairline intersection highlight -->
    <rect x="27.8" y="27.8" width="8.4" height="8.4" transform="rotate(45 32 32)" fill="#111214" fill-opacity="0.2" stroke="white" stroke-width="1.4" />
  </svg>
</template>
