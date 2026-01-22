<template>
  <div id="app" class="app-shell">
    <aside class="app-sidebar">
      <div class="sidebar-header">
        <div class="brand">
          <div class="logo">F</div>
          <span class="brand-text">frp client</span>
        </div>
      </div>
      
      <el-menu
        default-active="/"
        class="sidebar-menu"
        :router="true"
        @select="handleSelect"
      >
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
        <el-menu-item index="github">
          <el-icon><Link /></el-icon>
          <span>Help</span>
        </el-menu-item>
      </el-menu>

      <div class="sidebar-footer">
        <div class="theme-toggle" @click="toggleDark()">
          <el-icon v-if="isDark"><Moon /></el-icon>
          <el-icon v-else><Sunny /></el-icon>
          <span>{{ isDark ? 'Dark Mode' : 'Light Mode' }}</span>
        </div>
      </div>
    </aside>

    <main class="app-main">
      <header class="app-header">
        <div class="header-title">Dashboard</div>
        <div class="header-actions">
           <!-- Placeholder for future header actions -->
        </div>
      </header>
      
      <div class="content-wrapper">
        <router-view v-slot="{ Component }">
          <transition name="fade" mode="out-in">
            <component :is="Component" />
          </transition>
        </router-view>
      </div>
    </main>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useDark, useToggle } from '@vueuse/core'
import { Odometer, Files, Setting, Link, Moon, Sunny } from '@element-plus/icons-vue'

const isDark = useDark()
const toggleDark = useToggle(isDark)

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
  height: var(--header-height);
  display: flex;
  align-items: center;
  padding: 0 24px;
  border-bottom: 1px solid var(--el-border-color-lighter);
}

.brand {
  display: flex;
  align-items: center;
  gap: 12px;
  text-decoration: none;
  color: var(--el-text-color-primary);
}

.logo {
  width: 32px;
  height: 32px;
  background: linear-gradient(135deg, #38bdf8 0%, #3b82f6 100%);
  border-radius: 8px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: white;
  font-weight: 800;
  font-size: 18px;
  box-shadow: 0 4px 12px rgba(56, 189, 248, 0.3);
}

.brand-text {
  font-size: 18px;
  font-weight: 700;
  letter-spacing: -0.5px;
}

.sidebar-menu {
  flex: 1;
  border-right: none !important;
  background: transparent !important;
  padding: 24px 12px;
}

.app-sidebar .el-menu-item {
  border-radius: 8px;
  margin-bottom: 4px;
  height: 48px;
  color: var(--el-text-color-regular);
}

.app-sidebar .el-menu-item:hover {
  background-color: var(--el-fill-color-light);
  color: var(--el-text-color-primary);
}

.app-sidebar .el-menu-item.is-active {
  background-color: var(--el-color-primary-light-9);
  color: var(--el-color-primary);
  font-weight: 600;
}

.app-sidebar .el-menu-item .el-icon {
  font-size: 20px;
}

.sidebar-footer {
  padding: 24px;
  border-top: 1px solid var(--el-border-color-lighter);
}

.theme-toggle {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px;
  border-radius: 8px;
  cursor: pointer;
  color: var(--el-text-color-regular);
  transition: all 0.2s;
}

.theme-toggle:hover {
  background-color: var(--el-fill-color-light);
  color: var(--el-text-color-primary);
}

/* Main Content */
.app-main {
  flex: 1;
  margin-left: var(--sidebar-width);
  display: flex;
  flex-direction: column;
  width: calc(100% - var(--sidebar-width));
}

.app-header {
  height: var(--header-height);
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 0 40px;
  background: rgba(255, 255, 255, 0.8);
  backdrop-filter: blur(12px);
  position: sticky;
  top: 0;
  z-index: 40;
  border-bottom: 1px solid transparent;
}

html.dark .app-header {
  background: rgba(15, 23, 42, 0.8);
}

.header-title {
  font-size: 20px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}

.content-wrapper {
  padding: 32px 40px;
  flex: 1;
  max-width: 1600px;
  width: 100%;
  box-sizing: border-box;
  margin: 0 auto;
}

/* Responsive */
@media (max-width: 992px) {
  .app-sidebar {
    transform: translateX(-100%);
  }
  
  .app-main {
    margin-left: 0;
    width: 100%;
  }

  .content-wrapper {
    padding: 20px;
  }
}
</style>
