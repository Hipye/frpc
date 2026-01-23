<template>
  <div id="app" class="app-shell">
    <aside class="app-sidebar" :class="{ 'is-open': isSidebarOpen }">
      <div class="sidebar-header">
        <div class="brand">
          <div class="logo">
            <svg
              viewBox="0 0 24 24"
              fill="none"
              xmlns="http://www.w3.org/2000/svg"
            >
              <path
                d="M13 2L3 14H12L11 22L21 10H12L13 2Z"
                fill="currentColor"
                stroke="currentColor"
                stroke-width="2"
                stroke-linecap="round"
                stroke-linejoin="round"
              />
            </svg>
          </div>
          <div class="brand-info">
            <span class="brand-text">frp client</span>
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
          <el-menu-item index="/">
            <el-icon><Odometer /></el-icon>
            <span>Overview</span>
          </el-menu-item>
          <el-menu-item index="/profiles">
            <el-icon><Files /></el-icon>
            <span>Profiles</span>
          </el-menu-item>
          <el-menu-item index="/configure">
            <el-icon><Setting /></el-icon>
            <span>Configure</span>
          </el-menu-item>

          <div class="menu-spacer"></div>

          <div class="menu-label">EXTERNAL</div>
          <el-menu-item index="github">
            <el-icon><Link /></el-icon>
            <span>GitHub</span>
          </el-menu-item>
        </el-menu>
      </div>

      <div class="sidebar-footer">
        <div class="theme-card" @click="toggleDark()">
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
      <header class="app-header">
        <div class="header-left">
          <el-button class="mobile-toggle" @click="toggleSidebar" circle>
            <el-icon><Menu /></el-icon>
          </el-button>
          <h1 class="page-title">{{ pageTitle }}</h1>
        </div>
        <div class="header-right">
          <!-- Future user profile or notification area -->
          <div class="avatar-placeholder">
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
  background-color: var(--app-bg-color);
  color: var(--app-text-color);
}

/* Sidebar */
.app-sidebar {
  width: var(--sidebar-width);
  background: var(--el-bg-color);
  border-right: 1px solid var(--el-border-color-lighter);
  display: flex;
  flex-direction: column;
  position: fixed;
  height: 100vh;
  z-index: 50;
  transition: width 0.3s ease;
}

.sidebar-header {
  height: 100px;
  display: flex;
  align-items: center;
  padding: 0 32px;
}

.brand {
  display: flex;
  align-items: center;
  gap: 16px;
  text-decoration: none;
  color: var(--el-text-color-primary);
}

.logo {
  width: 42px;
  height: 42px;
  background: var(--gradient-primary);
  border-radius: 12px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: white;
  box-shadow: 0 8px 16px -4px rgba(99, 102, 241, 0.4);
}

.logo svg {
  width: 24px;
  height: 24px;
}

.brand-info {
  display: flex;
  flex-direction: column;
}

.brand-text {
  font-size: 20px;
  font-weight: 700;
  letter-spacing: -0.5px;
  line-height: 1.2;
}

.brand-version {
  font-size: 12px;
  color: var(--app-text-muted);
  font-weight: 500;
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
  font-weight: 700;
  color: var(--app-text-muted);
  letter-spacing: 0.1em;
  padding: 12px 16px 8px;
  margin-top: 12px;
}

.app-sidebar .el-menu-item {
  border-radius: 12px;
  margin-bottom: 4px;
  height: 50px;
  color: var(--el-text-color-regular);
  font-weight: 500;
  border: 1px solid transparent;
}

.app-sidebar .el-menu-item:hover {
  background-color: var(--el-fill-color-light);
  color: var(--el-text-color-primary);
}

.app-sidebar .el-menu-item.is-active {
  background: var(--el-color-primary-light-9);
  color: var(--el-color-primary);
  font-weight: 600;
  border-color: var(--el-color-primary-light-8);
}

.app-sidebar .el-menu-item .el-icon {
  font-size: 20px;
  margin-right: 12px;
}

.menu-spacer {
  height: 20px;
}

.sidebar-footer {
  padding: 24px;
  border-top: 1px solid var(--el-border-color-lighter);
}

.theme-card {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 16px;
  background: var(--el-fill-color-lighter);
  border-radius: 16px;
  cursor: pointer;
  transition: all 0.2s ease;
  border: 1px solid transparent;
}

.theme-card:hover {
  background: var(--el-fill-color);
  transform: translateY(-2px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.05);
}

.theme-icon {
  width: 36px;
  height: 36px;
  border-radius: 10px;
  background: var(--el-bg-color);
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--el-text-color-primary);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.05);
}

.theme-info {
  display: flex;
  flex-direction: column;
}

.theme-label {
  font-size: 14px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}

.theme-sub {
  font-size: 12px;
  color: var(--app-text-muted);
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
  background: var(--app-bg-color);
  /* We use simple background to blend in, or could use glass effect if we want header to float */
}

.page-title {
  font-size: 24px;
  font-weight: 700;
  color: var(--el-text-color-primary);
  letter-spacing: -0.5px;
}

.avatar-placeholder {
  width: 40px;
  height: 40px;
  border-radius: 50%;
  background: var(--el-fill-color-dark);
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--el-text-color-secondary);
  font-size: 20px;
  cursor: pointer;
}

.content-wrapper {
  padding: 16px 48px 48px;
  flex: 1;
  max-width: 1600px;
  width: 100%;
  box-sizing: border-box;
  margin: 0 auto;
}

.mobile-toggle {
  display: none;
  margin-right: 16px;
}

.sidebar-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.5);
  z-index: 45;
  backdrop-filter: blur(4px);
}

/* Responsive */
@media (max-width: 992px) {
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
  }
}
</style>
