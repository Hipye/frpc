<template>
  <div id="app" class="app-shell">
    <header class="app-header">
      <div class="app-header-content">
        <div class="brand">
          <a href="#">frp client</a>
        </div>
        <div class="dark-switch">
          <el-switch
            v-model="darkmodeSwitch"
            inline-prompt
            active-text="Dark"
            inactive-text="Light"
            @change="toggleDark"
            style="
              --el-switch-on-color: #444452;
              --el-switch-off-color: #589ef8;
            "
          />
        </div>
      </div>
    </header>
    <section class="app-main">
      <el-row class="app-layout">
        <el-col :xs="24" :md="5" :lg="4" class="app-sidebar">
          <el-menu
            default-active="1"
            mode="vertical"
            theme="light"
            router="true"
            @select="handleSelect"
          >
            <el-menu-item index="/">Overview</el-menu-item>
            <el-menu-item index="/profiles">Profiles</el-menu-item>
            <el-menu-item index="/configure">Configure</el-menu-item>
            <el-menu-item index="">Help</el-menu-item>
          </el-menu>
        </el-col>

        <el-col :xs="24" :md="19" :lg="20" class="app-content">
          <div class="content-inner">
            <router-view></router-view>
          </div>
        </el-col>
      </el-row>
    </section>
    <footer></footer>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { useDark, useToggle } from '@vueuse/core'

const isDark = useDark()
const darkmodeSwitch = ref(isDark)
const toggleDark = useToggle(isDark)

const handleSelect = (key: string) => {
  if (key == '') {
    window.open('https://github.com/fatedier/frp')
  }
}
</script>

<style>
body {
  margin: 0px;
  font-family:
    -apple-system,
    BlinkMacSystemFont,
    Helvetica Neue,
    sans-serif;
  background: var(--el-bg-color-page);
  color: var(--el-text-color-primary);
}

.app-shell {
  min-height: 100vh;
  display: flex;
  flex-direction: column;
}

.app-header {
  width: 100%;
  height: 64px;
  background: linear-gradient(135deg, #5aa7ff 0%, #4f8eea 100%);
  border-bottom: 1px solid rgba(255, 255, 255, 0.2);
}

html.dark .app-header {
  background: linear-gradient(135deg, #24364a 0%, #1f2b3a 100%);
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}

.app-header-content {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 100%;
  padding: 0 24px;
}

.app-main {
  flex: 1;
  padding: 20px 24px 32px;
}

.brand {
  display: flex;
  justify-content: flex-start;
}

.brand a {
  color: #fff;
  background-color: transparent;
  line-height: 24px;
  font-size: 22px;
  font-weight: 600;
  padding: 8px 0;
  text-decoration: none;
  letter-spacing: 0.3px;
}

.dark-switch {
  display: flex;
  justify-content: flex-end;
  flex-grow: 1;
  padding-left: 24px;
}

.app-layout {
  max-width: 1440px;
  margin: 0 auto;
  width: 100%;
  align-items: flex-start;
}

.app-sidebar {
  padding: 12px;
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-lighter);
  border-radius: 14px;
}

.app-sidebar .el-menu {
  border-right: none;
  background: transparent;
}

.app-sidebar .el-menu-item {
  border-radius: 10px;
  margin: 4px 8px;
  height: 44px;
  line-height: 44px;
}

.app-sidebar .el-menu-item.is-active {
  background: var(--el-color-primary-light-9);
  color: var(--el-color-primary);
}

.app-content {
  padding-left: 20px;
}

.content-inner {
  width: 100%;
}

@media (max-width: 992px) {
  .app-main {
    padding: 16px;
  }

  .app-sidebar {
    margin-bottom: 16px;
  }

  .app-content {
    padding-left: 0;
  }

  .app-sidebar .el-menu-item {
    margin: 4px 4px;
  }
}
</style>
