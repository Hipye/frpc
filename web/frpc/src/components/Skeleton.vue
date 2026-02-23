<template>
  <div class="skeleton" :class="variant" :style="{ width, height }"></div>
</template>

<script setup lang="ts">
withDefaults(defineProps<{
  variant?: 'text' | 'circular' | 'rectangular'
  width?: string
  height?: string
}>(), {
  variant: 'text',
  width: '100%',
  height: '1em'
})
</script>

<style scoped>
.skeleton {
  background: linear-gradient(
    90deg,
    rgba(255, 255, 255, 0.03) 0%,
    rgba(255, 255, 255, 0.08) 50%,
    rgba(255, 255, 255, 0.03) 100%
  );
  background-size: 200% 100%;
  animation: shimmer 1.5s linear infinite;
  border-radius: 4px;
}

.skeleton.text {
  height: 1em;
}

.skeleton.circular {
  border-radius: 50%;
}

.skeleton.rectangular {
  border-radius: 8px;
}

@keyframes shimmer {
  0% {
    background-position: -200% 0;
  }
  100% {
    background-position: 200% 0;
  }
}

@media (prefers-reduced-motion: reduce) {
  .skeleton {
    animation: none;
  }
}
</style>
