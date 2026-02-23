<template>
  <button
    ref="buttonRef"
    class="ripple-btn"
    :class="computedClass"
    :disabled="disabled"
    @click="handleClick"
  >
    <span class="ripple-btn-content">
      <slot></slot>
    </span>
    <span
      v-for="ripple in ripples"
      :key="ripple.id"
      class="ripple"
      :style="ripple.style"
    ></span>
  </button>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'

const props = defineProps<{
  class?: string
  disabled?: boolean
  variant?: 'primary' | 'secondary' | 'danger' | 'success' | 'warning'
}>()

const emit = defineEmits<{
  click: [event: MouseEvent]
}>()

const buttonRef = ref<HTMLButtonElement | null>(null)

interface RippleItem {
  id: number
  style: {
    left: string
    top: string
    width: string
    height: string
  }
}

const ripples = ref<RippleItem[]>([])
let rippleId = 0

const computedClass = computed(() => {
  return {
    [props.class || '']: !!props.class,
    [`ripple-btn-${props.variant || 'primary'}`]: true,
  }
})

const handleClick = (event: MouseEvent) => {
  if (props.disabled || !buttonRef.value) return

  const button = buttonRef.value
  const rect = button.getBoundingClientRect()
  const size = Math.max(rect.width, rect.height)

  const x = event.clientX - rect.left - size / 2
  const y = event.clientY - rect.top - size / 2

  const id = rippleId++

  const newRipple: RippleItem = {
    id,
    style: {
      left: `${x}px`,
      top: `${y}px`,
      width: `${size}px`,
      height: `${size}px`,
    },
  }

  ripples.value.push(newRipple)

  setTimeout(() => {
    ripples.value = ripples.value.filter((r: RippleItem) => r.id !== id)
  }, 600)

  emit('click', event)
}
</script>

<style scoped>
.ripple-btn {
  position: relative;
  overflow: hidden;
  cursor: pointer;
  border: none;
  outline: none;
  transition: transform 0.2s var(--ease-smooth), box-shadow 0.2s var(--ease-smooth);
}

.ripple-btn:disabled {
  cursor: not-allowed;
  opacity: 0.6;
}

.ripple-btn:not(:disabled):active {
  transform: scale(0.98);
}

.ripple-btn-content {
  position: relative;
  z-index: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
}

.ripple {
  position: absolute;
  border-radius: 50%;
  background: rgba(255, 255, 255, 0.3);
  pointer-events: none;
  animation: ripple 0.6s ease-out;
}

@keyframes ripple {
  0% {
    transform: scale(0);
    opacity: 1;
  }
  100% {
    transform: scale(4);
    opacity: 0;
  }
}

.ripple-btn-primary .ripple {
  background: rgba(255, 255, 255, 0.4);
}

.ripple-btn-secondary .ripple {
  background: rgba(57, 255, 20, 0.3);
}

.ripple-btn-danger .ripple {
  background: rgba(255, 255, 255, 0.4);
}
</style>

