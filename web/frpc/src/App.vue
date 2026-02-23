<template>
  <div id="app" class="app-shell">
    <header class="app-header">
      <div class="header-container">
        <div class="header-left">
          <div class="logo">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" class="text-neon">
              <path
                stroke-linecap="round"
                stroke-linejoin="round"
                stroke-width="2"
                d="M13 2L3 14H12L11 22L21 10H12L13 2Z"
              />
            </svg>
          </div>
          <div class="brand">
            <span class="brand-text">frpc</span>
            <span class="brand-version">v0.1.0</span>
          </div>
        </div>

        <nav class="header-nav">
          <a href="#/" class="nav-link cursor-pointer" :class="{ active: route.path === '/' }">Overview</a>
          <a href="#/profiles" class="nav-link cursor-pointer" :class="{ active: route.path === '/profiles' }">Profiles</a>
          <a href="#/configure" class="nav-link cursor-pointer" :class="{ active: route.path === '/configure' }">Configure</a>
        </nav>
      </div>
    </header>

    <main class="app-main">
      <div class="container">
        <router-view v-slot="{ Component, route: currentRoute }">
          <!-- Enhanced page transition with slide and scale -->
          <transition name="page-slide" mode="out-in">
            <div :key="currentRoute.path" class="page-transition-wrapper">
              <component :is="Component" />
            </div>
          </transition>
        </router-view>
      </div>
    </main>
  </div>
</template>

<script setup lang="ts">
import { useRoute } from 'vue-router'

const route = useRoute()
</script>

<style>
.app-shell {
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  background: var(--app-bg-color);
}

.app-header {
  height: var(--header-height);
  position: sticky;
  top: 0;
  z-index: 100;
  background: rgba(13, 13, 13, 0.95);
  backdrop-filter: blur(16px);
  -webkit-backdrop-filter: blur(16px);
  border-bottom: 1px solid var(--card-border);
}

.header-container {
  max-width: var(--max-width);
  margin: 0 auto;
  padding: 0 24px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  height: 100%;
  width: 100%;
  box-sizing: border-box;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 12px;
}

.logo {
  width: 36px;
  height: 36px;
}

.logo svg {
  width: 100%;
  height: 100%;
}

.brand {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.brand-text {
  font-size: 18px;
  font-weight: 700;
  color: var(--app-text-color);
}

.brand-version {
  font-size: 11px;
  color: var(--app-text-muted);
  font-weight: 500;
}

.header-nav {
  display: flex;
  gap: 32px;
  flex: 1;
  justify-content: center;
}

.nav-link {
  color: var(--app-text-muted);
  text-decoration: none;
  font-size: 14px;
  font-weight: 500;
  transition: all 0.3s var(--ease-smooth);
  padding: 8px 12px;
  position: relative;
  border-radius: 6px;
}

.nav-link:hover {
  color: var(--app-text-color);
  background: rgba(255, 255, 255, 0.03);
}

.nav-link.active {
  color: var(--neon-green);
  background: var(--neon-green-dim);
}

.nav-link.active:hover {
  background: rgba(57, 255, 20, 0.15);
}

.nav-link.active::after {
  content: '';
  position: absolute;
  bottom: -2px;
  left: 0;
  right: 0;
  height: 2px;
  background: var(--neon-green);
  box-shadow: 0 0 10px var(--neon-green-glow);
}

.app-main {
  flex: 1;
  display: flex;
  flex-direction: column;
  min-height: calc(100vh - var(--header-height));
}

.container {
  position: relative;
  max-width: var(--max-width);
  margin: 0 auto;
  width: 100%;
  padding: 0 24px;
  box-sizing: border-box;
  min-height: 100%;
}

/* Page transition wrapper - prevents layout jitter */
.page-transition-wrapper {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
}

/* Enhanced page slide + scale transition */
.page-slide-enter-active {
  transition: all 0.4s var(--ease-smooth);
}

.page-slide-leave-active {
  transition: all 0.3s var(--ease-sharp);
}

.page-slide-enter-from {
  opacity: 0;
  transform: translateX(20px) scale(0.98);
}

.page-slide-leave-to {
  opacity: 0;
  transform: translateX(-20px) scale(0.98);
}

.page-slide-leave-active {
  position: absolute;
  top: 0;
  right: 0;
  left: 0;
  width: 100%;
}

@media (max-width: 768px) {
  .header-container {
    padding: 0 16px;
  }

  .header-nav {
    display: none;
  }

  .brand-version {
    display: none;
  }

  .container {
    padding: 0 16px;
  }
}
</style>
