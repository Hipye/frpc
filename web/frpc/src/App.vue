<template>
  <div id="app" class="app-shell">
    <aside class="app-sidebar glass-card" :class="{ 'is-open': isSidebarOpen }">
      <div class="sidebar-header">
        <div class="brand glass-card border-gradient">
          <div class="logo">
            <svg
              viewBox="0 0 24 24"
              fill="none"
              xmlns="http://www.w3.org/2000/svg"
            >
              <path
                d="M13 2L3 14H12L11 22L21 10H12L13 2Z"
                fill="url(#logo-gradient)"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
              <defs>
                <linearGradient
                  id="logo-gradient"
                  x1="0%"
                  y1="0%"
                  x2="100%"
                  y2="100%"
                >
                  <stop
                    offset="0%"
                    style="stop-color: #667eea; stop-opacity: 1"
                  />
                  <stop
                    offset="100%"
                    style="stop-color: #764ba2; stop-opacity: 1"
                  />
                </linearGradient>
              </defs>
            </svg>
          </div>
          <div class="brand-info">
            <span class="brand-text text-gradient">frp client</span>
            <span class="brand-version">v0.1.0</span>
          </div>
        </div>
      </div>

      <div class="sidebar-content">
        <el-menu
          :default-active="activeRoute"
          class="sidebar-menu"
          :router="true"
          @select="handleSelect"
        >
          <div class="menu-label">MENU</div>
          <el-menu-item index="/" class="glass-menu-item">
            <el-icon><Odometer /></el-icon>
            <span>Overview</span>
          </el-menu-item>
          <el-menu-item index="/profiles" class="glass-menu-item">
            <el-icon><Files /></el-icon>
            <span>Profiles</span>
          </el-menu-item>
          <el-menu-item index="/configure" class="glass-menu-item">
            <el-icon><Setting /></el-icon>
            <span>Configure</span>
          </el-menu-item>

          <div class="menu-spacer"></div>

          <div class="menu-label">EXTERNAL</div>
          <el-menu-item index="github" class="glass-menu-item">
            <el-icon><Link /></el-icon>
            <span>GitHub</span>
          </el-menu-item>
        </el-menu>
      </div>

      <div class="sidebar-footer">
        <div
          class="theme-card glass-card border-gradient"
          @click="toggleDark()"
        >
          <div class="theme-icon">
            <el-icon v-if="isDark"><Moon /></el-icon>
            <el-icon v-else><Sunny /></el-icon>
          </div>
          <div class="theme-info">
            <span class="theme-label">{{
              isDark ? 'Dark Mode' : 'Light Mode'
            }}</span>
            <span class="theme-sub">Click to switch</span>
          </div>
        </div>
      </div>
    </aside>

    <main class="app-main">
      <div
        class="sidebar-overlay"
        v-if="isSidebarOpen"
        @click="isSidebarOpen = false"
      ></div>
      <header class="app-header glass-card">
        <div class="header-left">
          <el-button
            class="mobile-toggle glow-primary"
            @click="toggleSidebar"
            circle
          >
            <el-icon><Menu /></el-icon>
          </el-button>
          <h1 class="page-title text-gradient">{{ pageTitle }}</h1>
        </div>
        <div class="header-right">
          <div class="avatar-placeholder glass-card border-gradient">
            <el-icon><User /></el-icon>
          </div>
        </div>
      </header>

      <div class="content-wrapper">
        <router-view v-slot="{ Component }">
          <transition name="fade" mode="out-in">
            <keep-alive>
              <component :is="Component" />
            </keep-alive>
          </transition>
        </router-view>
      </div>
    </main>
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { useRoute } from 'vue-router'
import { useDark, useToggle } from '@vueuse/core'
import {
  Odometer,
  Files,
  Setting,
  Link,
  Moon,
  Sunny,
  User,
  Menu,
} from '@element-plus/icons-vue'

const isDark = useDark()
const toggleDark = useToggle(isDark)
const route = useRoute()
const isSidebarOpen = ref(false)

const toggleSidebar = () => {
  isSidebarOpen.value = !isSidebarOpen.value
}

const activeRoute = computed(() => route.path)

const pageTitle = computed(() => {
  switch (route.path) {
    case '/':
      return 'Dashboard Overview'
    case '/profiles':
      return 'Configuration Profiles'
    case '/configure':
      return 'System Configure'
    default:
      return 'Dashboard'
  }
})

const handleSelect = (key: string) => {
  if (key === 'github') {
    window.open('https://github.com/fatedier/frp')
  }
}
</script>

<style>
/* Global Layout */
.app-shell {
  display: flex;
  min-height: 100vh;
}

/* Sidebar with Glassmorphism */
.app-sidebar {
  width: var(--sidebar-width);
  display: flex;
  flex-direction: column;
  position: fixed;
  height: 100vh;
  z-index: 50;
  transition: all 0.3s var(--ease-smooth);
}

.sidebar-header {
  height: 120px;
  display: flex;
  align-items: center;
  padding: 0 24px;
}

.brand {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 20px;
  border-radius: 20px;
  transition: all 0.3s var(--ease-spring);
}

.brand:hover {
  transform: translateY(-3px);
  box-shadow: 0 10px 30px rgba(102, 126, 234, 0.3);
}

.logo {
  width: 52px;
  height: 52px;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  border-radius: 16px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: white;
  box-shadow: 0 8px 24px rgba(102, 126, 234, 0.4);
  position: relative;
  overflow: hidden;
}

.logo::before {
  content: '';
  position: absolute;
  inset: 0;
  background: linear-gradient(
    45deg,
    transparent 30%,
    rgba(255, 255, 255, 0.3) 50%,
    transparent 70%
  );
  animation: shine 3s linear infinite;
}

.logo svg {
  width: 28px;
  height: 28px;
  z-index: 1;
}

.brand-info {
  display: flex;
  flex-direction: column;
  z-index: 1;
}

.brand-text {
  font-size: 24px;
  font-weight: 800;
  letter-spacing: -0.5px;
  line-height: 1.2;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  background-clip: text;
}

.brand-version {
  font-size: 12px;
  color: var(--app-text-muted);
  font-weight: 600;
  margin-top: 4px;
}

.sidebar-content {
  flex: 1;
  padding: 0 16px;
  overflow-y: auto;
}

.sidebar-menu {
  border-right: none !important;
  background: transparent !important;
}

.menu-label {
  font-size: 11px;
  font-weight: 800;
  color: var(--app-text-muted);
  letter-spacing: 0.15em;
  padding: 20px 16px 8px;
  margin-top: 16px;
}

.glass-menu-item {
  border-radius: 16px;
  margin-bottom: 8px;
  height: 56px;
  color: var(--app-text-color);
  font-weight: 600;
  border: 1px solid rgba(255, 255, 255, 0.1);
  background: rgba(255, 255, 255, 0.1);
  backdrop-filter: blur(10px);
  transition: all 0.3s var(--ease-spring);
}

.glass-menu-item:hover {
  background: rgba(255, 255, 255, 0.2);
  border-color: rgba(102, 126, 234, 0.3);
  color: var(--el-color-primary);
  transform: translateX(4px);
  box-shadow: 0 4px 12px rgba(102, 126, 234, 0.2);
}

.glass-menu-item.is-active {
  background: rgba(102, 126, 234, 0.2);
  color: var(--el-color-primary);
  border-color: rgba(102, 126, 234, 0.4);
  box-shadow:
    0 4px 16px rgba(102, 126, 234, 0.3),
    inset 0 0 20px rgba(102, 126, 234, 0.1);
}

.glass-menu-item .el-icon {
  font-size: 20px;
  margin-right: 12px;
}

.menu-spacer {
  height: 24px;
}

.sidebar-footer {
  padding: 24px;
}

.theme-card {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 20px;
  border-radius: 20px;
  cursor: pointer;
  transition: all 0.3s var(--ease-spring);
}

.theme-card:hover {
  transform: translateY(-3px) scale(1.02);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.2);
}

.theme-icon {
  width: 44px;
  height: 44px;
  border-radius: 12px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--el-color-primary);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
  position: relative;
  overflow: hidden;
}

.theme-icon::before {
  content: '';
  position: absolute;
  inset: 0;
  background: linear-gradient(
    135deg,
    rgba(102, 126, 234, 0.2),
    rgba(118, 75, 162, 0.2)
  );
  opacity: 0;
  transition: opacity 0.3s;
}

.theme-card:hover .theme-icon::before {
  opacity: 1;
}

.theme-icon .el-icon {
  font-size: 22px;
  z-index: 1;
}

.theme-info {
  display: flex;
  flex-direction: column;
}

.theme-label {
  font-size: 15px;
  font-weight: 700;
  color: var(--app-text-color);
}

.theme-sub {
  font-size: 12px;
  color: var(--app-text-muted);
  margin-top: 2px;
}

/* Main Content */
.app-main {
  flex: 1;
  margin-left: var(--sidebar-width);
  display: flex;
  flex-direction: column;
  width: calc(100% - var(--sidebar-width));
  position: relative;
}

.app-header {
  height: var(--header-height);
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 48px;
  position: sticky;
  top: 0;
  z-index: 40;
  border-radius: 0 0 24px 0;
  backdrop-filter: blur(24px);
}

.page-title {
  font-size: 28px;
  font-weight: 800;
  letter-spacing: -0.5px;
  margin: 0;
}

.avatar-placeholder {
  width: 44px;
  height: 44px;
  border-radius: 50%;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--app-text-color);
  font-size: 22px;
  cursor: pointer;
  transition: all 0.3s var(--ease-spring);
}

.avatar-placeholder:hover {
  transform: scale(1.1);
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.2);
}

.content-wrapper {
  padding: 24px 48px 48px;
  flex: 1;
  max-width: 1600px;
  width: 100%;
  box-sizing: border-box;
  margin: 0 auto;
}

.mobile-toggle {
  display: none;
  margin-right: 16px;
  border: none;
  background: rgba(102, 126, 234, 0.2);
  color: var(--el-color-primary);
  transition: all 0.3s var(--ease-spring);
}

.mobile-toggle:hover {
  background: rgba(102, 126, 234, 0.3);
  transform: scale(1.1);
}

.sidebar-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.6);
  backdrop-filter: blur(8px);
  z-index: 45;
}

/* Responsive */
@media (max-width: 1024px) {
  .mobile-toggle {
    display: flex;
  }

  .app-sidebar {
    transform: translateX(-100%);
  }

  .app-sidebar.is-open {
    transform: translateX(0);
  }

  .app-main {
    margin-left: 0;
    width: 100%;
  }

  .content-wrapper {
    padding: 24px;
  }

  .app-header {
    padding: 0 24px;
    border-radius: 0;
  }
}

/* Dark mode adjustments */
html.dark .brand {
  background: rgba(30, 41, 59, 0.6);
}

html.dark .glass-menu-item {
  background: rgba(30, 41, 59, 0.4);
  border-color: rgba(255, 255, 255, 0.08);
}

html.dark .glass-menu-item:hover {
  background: rgba(30, 41, 59, 0.6);
}

html.dark .glass-menu-item.is-active {
  background: rgba(139, 92, 246, 0.2);
  border-color: rgba(139, 92, 246, 0.4);
  box-shadow:
    0 4px 16px rgba(139, 92, 246, 0.3),
    inset 0 0 20px rgba(139, 92, 246, 0.1);
}
</style>
