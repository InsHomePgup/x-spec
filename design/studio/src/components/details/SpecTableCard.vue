<script setup lang="ts">
import { Check, Copy } from 'lucide-vue-next'
import { ref } from 'vue'

export interface SpecRow {
  label: string
  value: string
  mono?: boolean
  tone?: 'default' | 'warning' | 'healthy' | 'critical'
}

const props = defineProps<{
  title: string
  subtitle?: string
  rows: SpecRow[]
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

function toneColor(tone?: SpecRow['tone']): string {
  if (tone === 'warning') return 'var(--sl-amber)'
  if (tone === 'critical') return 'var(--sl-rose)'
  if (tone === 'healthy') return 'var(--sl-emerald)'
  return 'var(--sl-text)'
}
</script>

<template>
  <section class="sl-card overflow-hidden">
    <div
      class="flex items-center justify-between gap-3 border-b px-4 py-3"
      style="border-color: var(--sl-border-subtle)"
    >
      <div class="min-w-0">
        <h3 class="truncate text-[13.5px] font-semibold" style="color: var(--sl-text)">{{ title }}</h3>
        <p v-if="subtitle" class="mt-0.5 truncate text-[11.5px]" style="color: var(--sl-text-muted)">
          {{ subtitle }}
        </p>
      </div>
      <button
        type="button"
        class="inline-flex shrink-0 cursor-pointer items-center gap-1 rounded-md border px-2 py-1 text-[11px] transition-colors"
        style="background: var(--sl-surface); border-color: var(--sl-border); color: var(--sl-text-secondary)"
        @click="copySection"
      >
        <Check v-if="copied" class="h-3 w-3" style="color: var(--sl-emerald)" />
        <Copy v-else class="h-3 w-3" />
        <span>{{ copied ? '已复制' : '复制' }}</span>
      </button>
    </div>

    <dl class="divide-y" style="border-color: var(--sl-border-subtle)">
      <div
        v-for="row in rows"
        :key="row.label"
        class="grid grid-cols-1 gap-1 px-4 py-2.5 text-[12.5px] sm:grid-cols-[180px_1fr] sm:items-center sm:gap-4"
        style="border-color: var(--sl-border-subtle)"
      >
        <dt style="color: var(--sl-text-muted)">{{ row.label }}</dt>
        <dd
          class="break-words font-medium"
          :class="row.mono ? 'font-mono-num text-[12px]' : 'tabular-nums'"
          :style="{ color: toneColor(row.tone) }"
        >
          {{ row.value }}
        </dd>
      </div>
    </dl>
  </section>
</template>
