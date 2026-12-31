<script setup lang="ts">
import type { HardwareProfile } from '@x-spec/contracts'
import { Check, Copy, Laptop, Monitor, RefreshCw } from 'lucide-vue-next'
import { computed, ref } from 'vue'

const props = defineProps<{
  profile: HardwareProfile
  scanning: boolean
}>()

const emit = defineEmits<{
  rescan: []
  toast: [message: string]
}>()

const copied = ref(false)

const fullIdentity = computed(() =>
  `${props.profile.identity.brand} ${props.profile.identity.model}`.trim(),
)

async function copyIdentity() {
  const text = `${fullIdentity.value} (${props.profile.identity.skuOrSpec})`
  try {
    await navigator.clipboard.writeText(text)
    copied.value = true
    emit('toast', `已复制${props.profile.identity.sourceLabel}：${text}`)
    window.setTimeout(() => {
      copied.value = false
    }, 1800)
  } catch {
    emit('toast', '复制失败，请手动选中复制')
  }
}
</script>

<template>
  <section class="xs-card flex flex-nowrap items-center justify-between gap-3 px-4 py-3">
    <div class="flex min-w-0 flex-1 items-center gap-3.5">
      <div
        class="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl border"
        style="background: var(--xs-surface-muted); border-color: var(--xs-border); color: var(--xs-text)"
      >
        <Laptop v-if="profile.category === 'laptop'" class="h-5 w-5" />
        <Monitor v-else class="h-5 w-5" />
      </div>
      <div class="min-w-0 flex-1">
        <div class="flex flex-nowrap items-center gap-2 min-w-0">
          <span
            class="shrink-0 rounded-md px-1.5 py-0.5 text-[10.5px] font-medium"
            style="background: var(--xs-accent-soft); color: var(--xs-accent)"
          >
            {{ profile.identity.sourceLabel }}
          </span>
          <h1 class="truncate text-[15.5px] font-semibold tracking-tight" :title="fullIdentity" style="color: var(--xs-text)">
            {{ fullIdentity }}
          </h1>
          <span
            class="shrink-0 rounded-md border px-2 py-0.5 font-mono-num text-[11px]"
            style="background: var(--xs-surface-muted); border-color: var(--xs-border); color: var(--xs-text-secondary)"
          >
            {{ profile.identity.skuOrSpec }}
          </span>
          <button
            type="button"
            class="inline-flex h-6 shrink-0 cursor-pointer items-center gap-1 rounded-md border px-2 text-[11px] transition-colors hover:border-[var(--xs-accent-border)]"
            style="background: var(--xs-surface); border-color: var(--xs-border); color: var(--xs-text-secondary)"
            @click="copyIdentity"
          >
            <Check v-if="copied" class="h-3 w-3" style="color: var(--xs-emerald)" />
            <Copy v-else class="h-3 w-3" />
            <span>{{ copied ? '已复制' : profile.category === 'laptop' ? '复制型号' : '复制主板型号' }}</span>
          </button>
        </div>
        <p class="mt-1 truncate text-[12px]" style="color: var(--xs-text-muted)">
          {{ profile.category === 'laptop' ? '笔记本' : '台式机' }}
          <span class="mx-1.5 opacity-40">·</span>
          {{ profile.os.name }} {{ profile.os.edition }}
          <span class="mx-1.5 opacity-40">·</span>
          <span class="tabular-nums">Build {{ profile.os.build }}</span>
          <span class="mx-1.5 opacity-40">·</span>
          <span class="tabular-nums">已运行 {{ profile.os.uptimeLabel }}</span>
        </p>
      </div>
    </div>

    <button
      type="button"
      :disabled="scanning"
      class="inline-flex h-9 shrink-0 cursor-pointer items-center gap-1.5 rounded-lg border px-3 text-[12px] font-medium transition-colors disabled:opacity-60"
      style="background: var(--xs-surface); border-color: var(--xs-border); color: var(--xs-text)"
      @click="emit('rescan')"
    >
      <RefreshCw class="h-3.5 w-3.5" :class="{ 'animate-spin': scanning }" />
      <span>刷新数据</span>
    </button>
  </section>
</template>
