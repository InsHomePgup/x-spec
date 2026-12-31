<script setup lang="ts">
import { Check, Copy } from 'lucide-vue-next'
import { ref } from 'vue'

export interface SpecRow {
  label: string
  value: string
  mono?: boolean
}

const props = defineProps<{
  title: string
  subtitle?: string
  rows: SpecRow[]
  compact?: boolean
}>()

const copied = ref(false)

async function copySection() {
  const text = [
    `## ${props.title}`,
    ...props.rows.map((r) => `- ${r.label}: ${r.value}`),
  ].join('\n')
  try {
    await navigator.clipboard.writeText(text)
    copied.value = true
    window.setTimeout(() => {
      copied.value = false
    }, 1600)
  } catch {
    copied.value = false
  }
}
</script>

<template>
  <section class="xs-card min-w-0 overflow-hidden">
    <div
      class="flex items-center justify-between gap-3 border-b px-4 py-2.5"
      style="border-color: var(--xs-border-subtle)"
    >
      <div class="min-w-0">
        <h3 class="truncate text-[13px] font-semibold" style="color: var(--xs-text)">{{ title }}</h3>
        <p v-if="subtitle" class="mt-0.5 truncate text-[11px]" style="color: var(--xs-text-muted)">
          {{ subtitle }}
        </p>
      </div>
      <button
        type="button"
        class="inline-flex shrink-0 cursor-pointer items-center gap-1 rounded-md border px-2 py-1 text-[11px] transition-colors"
        style="background: var(--xs-surface); border-color: var(--xs-border); color: var(--xs-text-secondary)"
        @click="copySection"
      >
        <Check v-if="copied" class="h-3 w-3" style="color: var(--xs-emerald)" />
        <Copy v-else class="h-3 w-3" />
        <span>{{ copied ? '已复制' : '复制' }}</span>
      </button>
    </div>

    <dl class="divide-y" style="border-color: var(--xs-border-subtle)">
      <div
        v-for="row in rows"
        :key="row.label"
        class="grid grid-cols-1 gap-1 px-4 py-2 text-[12px] sm:items-center sm:gap-3"
        :class="compact ? 'sm:grid-cols-[120px_1fr]' : 'sm:grid-cols-[180px_1fr]'"
        style="border-color: var(--xs-border-subtle)"
      >
        <dt class="truncate" style="color: var(--xs-text-muted)">{{ row.label }}</dt>
        <dd
          class="truncate font-medium"
          :class="row.mono ? 'font-mono-num text-[11.5px]' : 'tabular-nums'"
          :title="row.value"
          style="color: var(--xs-text)"
        >
          {{ row.value }}
        </dd>
      </div>
    </dl>
  </section>
</template>
