<script setup lang="ts">
import type { HardwareProfile } from '@x-spec/contracts'
import DeviceAdaptiveCards from '../components/overview/DeviceAdaptiveCards.vue'
import HardwareBentoGrid from '../components/overview/HardwareBentoGrid.vue'
import MachineHeroBanner from '../components/overview/MachineHeroBanner.vue'

defineProps<{
  profile: HardwareProfile
  scanning: boolean
}>()

const emit = defineEmits<{
  rescan: []
  toast: [message: string]
  'open-details': [category: string]
}>()
</script>

<template>
  <div class="mx-auto flex max-w-[1040px] flex-col gap-2.5">
    <MachineHeroBanner
      :profile="profile"
      :scanning="scanning"
      @rescan="emit('rescan')"
      @toast="emit('toast', $event)"
    />

    <HardwareBentoGrid :profile="profile" @inspect-category="emit('open-details', $event)" />

    <DeviceAdaptiveCards :profile="profile" @inspect-category="emit('open-details', $event)" />
  </div>
</template>
