<template>
  <span :class="class">{{ animatedValue }}</span>
</template>

<script setup lang="ts">
import { ref, watch, onMounted } from 'vue'

const props = defineProps<{
  value: number
  duration?: number
  class?: string
}>()

const animatedValue = ref('0')
let animationFrame: number | null = null

const animateNumber = (start: number, end: number, duration: number) => {
  const startTime = performance.now()

  const update = (currentTime: number) => {
    const elapsed = currentTime - startTime
    const progress = Math.min(elapsed / duration, 1)

    const easeOutQuad = 1 - (1 - progress) * (1 - progress)
    const current = Math.floor(start + (end - start) * easeOutQuad)

    animatedValue.value = current.toString()

    if (progress < 1) {
      animationFrame = requestAnimationFrame(update)
    }
  }

  if (animationFrame !== null) {
    cancelAnimationFrame(animationFrame)
  }
  animationFrame = requestAnimationFrame(update)
}

watch(() => props.value, (newValue, oldValue) => {
  const duration = props.duration || 1000
  animateNumber(oldValue || 0, newValue, duration)
}, { immediate: true })

onMounted(() => {
  const duration = props.duration || 1000
  animateNumber(0, props.value, duration)
})
</script>
