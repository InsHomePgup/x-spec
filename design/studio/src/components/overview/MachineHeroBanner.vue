<script setup lang="ts">
import type { HardwareProfile } from '@x-spec/contracts'
import { Laptop, Monitor, RefreshCw } from 'lucide-vue-next'

defineProps<{
  profile: HardwareProfile
  scanning: boolean
}>()

const emit = defineEmits<{
  rescan: []
}>()
</script>

<template>
  <section class="xs-card flex flex-wrap items-center justify-between gap-4 px-5 py-4">
    <div class="flex min-w-0 items-center gap-3.5">
      <div
        class="flex h-11 w-11 shrink-0 items-center justify-center rounded-xl border"
        style="background: var(--xs-surface-muted); border-color: var(--xs-border); color: var(--xs-text)"
      >
        <Laptop v-if="profile.category === 'laptop'" class="h-5 w-5" />
        <Monitor v-else class="h-5 w-5" />
      </div>
      <div class="min-w-0">
        <div class="flex flex-wrap items-center gap-2">
          <h1 class="truncate text-[16px] font-semibold tracking-tight" style="color: var(--xs-text)">
            {{ profile.displayName }}
          </h1>
          <span
            class="rounded-md px-2 py-0.5 text-[11px] font-medium"
            style="background: var(--xs-surface-muted); color: var(--xs-text-secondary)"
          >
            {{ profile.category === 'laptop' ? '笔记本' : '台式机' }}
          </span>
          <span
            class="rounded-md border px-2 py-0.5 text-[11px] font-medium"
            style="background: var(--xs-surface); border-color: var(--xs-border); color: var(--xs-text-muted)"
          >
            {{ profile.os.name }} {{ profile.os.edition }}
          </span>
        </div>
        <p class="mt-0.5 truncate text-[12px]" style="color: var(--xs-text-muted)">
          {{ profile.subtitle }}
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
