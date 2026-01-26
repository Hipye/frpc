<template>
  <div class="overview-container">
    <div class="stats-grid">
      <div class="stat-card glass-card border-gradient primary-gradient">
        <div class="card-glow"></div>
        <div class="stat-content">
          <div class="stat-value">{{ statusList.length }}</div>
          <div class="stat-label">Total Proxies</div>
        </div>
        <div class="stat-icon-bg">
          <el-icon><Odometer /></el-icon>
        </div>
      </div>

      <div class="stat-card glass-card border-gradient success-gradient">
        <div class="card-glow"></div>
        <div class="stat-content">
          <div class="stat-value">{{ activeCount }}</div>
          <div class="stat-label">Active Running</div>
        </div>
        <div class="stat-icon-bg">
          <el-icon><Check /></el-icon>
        </div>
      </div>

      <div
        class="stat-card glass-card border-gradient"
        :class="errorCount > 0 ? 'danger-gradient' : 'neutral-card'"
      >
        <div class="card-glow" :class="{ 'error-glow': errorCount > 0 }"></div>
        <div class="stat-content">
          <div class="stat-value">{{ errorCount }}</div>
          <div class="stat-label">Errors Detected</div>
        </div>
        <div class="stat-icon-bg">
          <el-icon v-if="errorCount > 0"><Warning /></el-icon>
          <el-icon v-else><CircleCheck /></el-icon>
        </div>
      </div>
    </div>

    <div class="list-section">
      <div class="section-header glass-card">
        <div class="header-left">
          <h3 class="text-gradient">Active Proxies</h3>
          <span class="header-subtitle" :class="{ pulse: lastUpdatePulse }"
            >Real-time status of your tunnels • Last updated:
            {{ lastUpdateTime }}</span
          >
        </div>
        <div class="header-actions">
          <el-button
            @click="fetchData"
            :loading="loading"
            circle
            size="large"
            class="refresh-btn glass-card border-gradient"
          >
            <el-icon><Refresh /></el-icon>
          </el-button>
        </div>
      </div>

      <transition-group
        v-if="statusList.length > 0"
        class="proxy-grid"
        name="proxy-fade"
        tag="div"
      >
        <div
          v-for="proxy in statusList"
          :key="proxy.name"
          class="proxy-card glass-card border-gradient"
          :class="{
            'is-active': proxy.status === 'running',
            'has-error': proxy.err,
          }"
        >
          <div class="card-status-bar"></div>

          <div class="card-main">
            <div class="card-header">
              <div class="proxy-identity">
                <div class="proxy-titles">
                  <div class="name-row">
                    <el-tooltip
                      :content="getDisplayName(proxy.name)"
                      placement="top"
                      :show-after="500"
                    >
                      <div class="proxy-name">
                        {{ getDisplayName(proxy.name) }}
                      </div>
                    </el-tooltip>
                    <span class="name-suffix glass-card">
                      {{ getNameSuffix(getDisplayName(proxy.name)) }}
                    </span>
                  </div>
                  <div class="proxy-plugin glass-card" v-if="proxy.plugin">
                    Plugin: {{ proxy.plugin }}
                  </div>
                </div>
              </div>
            </div>

            <div class="card-body">
              <div class="info-list">
                <div class="info-item glass-card">
                  <span class="label">Local</span>
                  <div class="value-wrapper">
                    <el-tooltip
                      :content="proxy.local_addr"
                      placement="top"
                      :show-after="500"
                    >
                      <span class="value">{{ proxy.local_addr }}</span>
                    </el-tooltip>
                  </div>
                </div>
                <div class="info-item glass-card">
                  <span class="label">Remote</span>
                  <div class="value-wrapper">
                    <el-tooltip
                      :content="proxy.remote_addr"
                      placement="top"
                      :show-after="500"
                    >
                      <span class="value">{{ proxy.remote_addr }}</span>
                    </el-tooltip>
                  </div>
                </div>
              </div>
            </div>

            <div class="error-msg glass-card error-glass" v-if="proxy.err">
              <el-icon><Warning /></el-icon>
              <span>{{ proxy.err }}</span>
            </div>
            <div class="card-footer">
              <div class="status-badge glass-card" :class="proxy.status">
                <span class="dot"></span>
                {{ proxy.status }}
              </div>
              <span class="protocol-badge glass-card">{{ proxy.type }}</span>
            </div>
          </div>
        </div>
      </transition-group>

      <el-empty v-else description="No proxies found" :image-size="200" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, computed, onActivated } from 'vue'
import { ElMessage } from 'element-plus'
import {
  Odometer,
  Check,
  Warning,
  CircleCheck,
  Refresh,
} from '@element-plus/icons-vue'

interface ProxyStatus {
  name: string
  type: string
  local_addr: string
  plugin: string
  remote_addr: string
  status: string
  err: string
}

const statusList = ref<ProxyStatus[]>([])
const loading = ref(false)
const lastUpdateTime = ref(new Date().toLocaleTimeString())
const lastUpdatePulse = ref(false)
let lastUpdateTimer: ReturnType<typeof setTimeout> | null = null

const activeCount = computed(
  () => statusList.value.filter((p) => p.status === 'running').length,
)
const errorCount = computed(() => statusList.value.filter((p) => p.err).length)

const getDisplayName = (name: string) => {
  if (!name) return ''
  const splitIndex = name.indexOf('.')
  return splitIndex >= 0 ? name.slice(splitIndex + 1) : name
}

const getNameSuffix = (name: string) => {
  if (!name) return ''
  return name.length > 10 ? name.slice(-10) : name
}

const fetchData = () => {
  loading.value = true
  fetch('/api/status', { credentials: 'include' })
    .then((res) => res.json())
    .then((json) => {
      const list: ProxyStatus[] = []
      for (let key in json) {
        for (let ps of json[key]) {
          list.push(ps)
        }
      }
      statusList.value = list
      lastUpdateTime.value = new Date().toLocaleTimeString()
      lastUpdatePulse.value = true
      if (lastUpdateTimer) {
        clearTimeout(lastUpdateTimer)
      }
      lastUpdateTimer = setTimeout(() => {
        lastUpdatePulse.value = false
        lastUpdateTimer = null
      }, 800)
    })
    .catch((err) => {
      ElMessage({
        showClose: true,
        message: 'Get status info from frpc failed! ' + err,
        type: 'warning',
      })
    })
    .finally(() => {
      loading.value = false
    })
}

onActivated(() => {
  fetchData()
})
</script>

<style scoped>
.overview-container {
  display: flex;
  flex-direction: column;
  gap: 48px;
}

/* Stats */
.stats-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 32px;
}

.stat-card {
  position: relative;
  height: 160px;
  border-radius: 28px;
  padding: 36px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  overflow: hidden;
  transition: all 0.4s var(--ease-spring);
  animation: stats-pop 0.6s var(--ease-bounce) both;
}

.stat-card:hover {
  transform: translateY(-8px) scale(1.02);
  box-shadow: 0 20px 40px rgba(0, 0, 0, 0.2);
}

.stats-grid .stat-card:nth-child(2) {
  animation-delay: 0.1s;
}

.stats-grid .stat-card:nth-child(3) {
  animation-delay: 0.2s;
}

.primary-gradient {
  background: var(--gradient-primary);
  color: white;
}

.success-gradient {
  background: var(--gradient-success);
  color: white;
}

.danger-gradient {
  background: var(--gradient-danger);
  color: white;
}

.neutral-card {
  background: rgba(255, 255, 255, 0.4);
  color: var(--app-text-color);
}

html.dark .neutral-card {
  background: rgba(30, 41, 59, 0.5);
}

.card-glow {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  height: 6px;
  background: transparent;
  transition: all 0.3s var(--ease-smooth);
}

.is-active .card-glow,
.danger-gradient .card-glow {
  background: rgba(255, 255, 255, 0.4);
}

html.dark .is-active .card-glow,
html.dark .danger-gradient .card-glow {
  background: rgba(255, 255, 255, 0.2);
}

.stat-content {
  position: relative;
  z-index: 2;
}

.stat-value {
  font-size: 56px;
  font-weight: 800;
  line-height: 1;
  margin-bottom: 8px;
  text-shadow: 0 2px 10px rgba(0, 0, 0, 0.2);
}

.stat-label {
  font-size: 16px;
  font-weight: 600;
  opacity: 0.95;
}

.stat-icon-bg {
  position: absolute;
  right: -30px;
  bottom: -30px;
  font-size: 160px;
  opacity: 0.15;
  transform: rotate(-15deg);
  pointer-events: none;
}

/* List Section */
.list-section {
  display: flex;
  flex-direction: column;
  gap: 28px;
}

.section-header {
  padding: 24px 32px;
  border-radius: 24px;
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.header-left h3 {
  font-size: 24px;
  margin-bottom: 6px;
}

.header-subtitle {
  color: var(--app-text-muted);
  font-size: 14px;
  font-weight: 500;
}

.header-subtitle.pulse {
  animation: subtitle-pulse 1s var(--ease-spring);
}

.header-actions {
  display: flex;
  gap: 12px;
}

.refresh-btn {
  width: 50px;
  height: 50px;
  display: flex;
  align-items: center;
  justify-content: center;
  border: none;
  background: rgba(102, 126, 234, 0.1);
  color: var(--el-color-primary);
  cursor: pointer;
  transition: all 0.3s var(--ease-spring);
  box-shadow: 0 4px 12px rgba(102, 126, 234, 0.2);
}

.refresh-btn:hover {
  background: rgba(102, 126, 234, 0.2);
  transform: scale(1.1) rotate(180deg);
}

/* Proxy Grid */
.proxy-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(420px, 1fr));
  gap: 28px;
}

.proxy-card {
  border-radius: 24px;
  overflow: hidden;
  transition: all 0.4s var(--ease-spring);
  display: flex;
  height: 100%;
  padding: 4px;
}

.proxy-card:hover {
  transform: translateY(-6px) scale(1.01);
  box-shadow: 0 24px 48px rgba(0, 0, 0, 0.15);
}

.proxy-card.is-active:hover {
  box-shadow: 0 24px 48px rgba(16, 185, 129, 0.2);
}

.proxy-card.has-error:hover {
  box-shadow: 0 24px 48px rgba(239, 68, 68, 0.2);
}

.card-status-bar {
  width: 6px;
  background: rgba(0, 0, 0, 0.1);
  border-radius: 12px 0 0 12px;
  transition: all 0.3s var(--ease-smooth);
}

.is-active .card-status-bar {
  background: var(--el-color-success);
  box-shadow: 0 0 20px rgba(16, 185, 129, 0.4);
}

.has-error .card-status-bar {
  background: var(--el-color-danger);
  box-shadow: 0 0 20px rgba(239, 68, 68, 0.4);
}

.card-main {
  flex: 1;
  padding: 28px;
  display: flex;
  flex-direction: column;
  gap: 20px;
  min-width: 0;
}

.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 16px;
}

.proxy-identity {
  display: flex;
  gap: 16px;
  align-items: center;
  min-width: 0;
  flex: 1;
}

.proxy-titles {
  display: flex;
  flex-direction: column;
  min-width: 0;
  flex: 1;
}

.name-row {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  min-width: 0;
  flex-wrap: wrap;
}

.proxy-name {
  font-weight: 800;
  font-size: 18px;
  color: var(--app-text-color);
  white-space: normal;
  overflow-wrap: anywhere;
  word-break: break-word;
  line-height: 1.4;
  max-width: 100%;
  flex: 1;
}

.name-suffix {
  font-size: 11px;
  color: var(--app-text-muted);
  padding: 4px 10px;
  border-radius: 10px;
  letter-spacing: 0.05em;
  flex-shrink: 0;
  align-self: flex-start;
  font-weight: 700;
}

.proxy-plugin {
  font-size: 12px;
  color: var(--el-color-primary);
  margin-top: 4px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  padding: 6px 14px;
  border-radius: 10px;
  font-weight: 600;
}

.info-list {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 14px;
}

.info-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 18px;
  border-radius: 12px;
  gap: 16px;
  background: rgba(255, 255, 255, 0.3);
  transition: all 0.3s var(--ease-smooth);
}

html.dark .info-item {
  background: rgba(30, 41, 59, 0.4);
}

.info-item:hover {
  background: rgba(255, 255, 255, 0.5);
  transform: translateY(-2px);
}

html.dark .info-item:hover {
  background: rgba(30, 41, 59, 0.6);
}

.value-wrapper {
  flex: 1;
  min-width: 0;
  text-align: right;
}

.label {
  font-size: 12px;
  color: var(--app-text-muted);
  font-weight: 700;
  flex-shrink: 0;
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.value {
  font-family: var(--font-mono);
  font-size: 13px;
  color: var(--app-text-color);
  font-weight: 700;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
  white-space: normal;
  word-break: break-all;
}

.error-msg {
  margin-top: 4px;
  display: flex;
  align-items: flex-start;
  gap: 10px;
  color: var(--el-color-danger);
  font-size: 13px;
  padding: 12px 16px;
  border-radius: 12px;
  line-height: 1.5;
  background: rgba(239, 68, 68, 0.1);
  border-color: rgba(239, 68, 68, 0.2);
  font-weight: 600;
}

.html .dark .error-msg {
  background: rgba(239, 68, 68, 0.15);
}

.card-footer {
  display: flex;
  align-items: center;
  gap: 10px;
  padding-top: 4px;
}

.status-badge {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 11px;
  font-weight: 800;
  padding: 6px 14px;
  border-radius: 10px;
  text-transform: uppercase;
  flex-shrink: 0;
  letter-spacing: 0.05em;
  background: rgba(0, 0, 0, 0.05);
  transition: all 0.3s var(--ease-smooth);
}

html.dark .status-badge {
  background: rgba(255, 255, 255, 0.05);
}

.status-badge .dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background-color: currentColor;
}

.status-badge.running {
  background: rgba(16, 185, 129, 0.15);
  color: var(--el-color-success);
}

.status-badge.running .dot {
  box-shadow: 0 0 0 2px rgba(16, 185, 129, 0.3);
  animation: pulse 2s infinite;
}

.html .dark .status-badge.running {
  background: rgba(16, 185, 129, 0.2);
}

.protocol-badge {
  font-size: 11px;
  font-weight: 800;
  color: var(--app-text-color);
  padding: 6px 12px;
  border-radius: 10px;
  text-transform: uppercase;
  background: rgba(0, 0, 0, 0.05);
  letter-spacing: 0.05em;
  transition: all 0.3s var(--ease-smooth);
}

html.dark .protocol-badge {
  background: rgba(255, 255, 255, 0.05);
  color: var(--app-text-muted);
}

@keyframes stats-pop {
  0% {
    opacity: 0;
    transform: translateY(20px) scale(0.9);
  }
  100% {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}

@keyframes subtitle-pulse {
  0% {
    color: var(--app-text-muted);
  }
  30% {
    color: var(--el-color-primary);
  }
  100% {
    color: var(--app-text-muted);
  }
}

@keyframes pulse {
  0% {
    opacity: 1;
    box-shadow: 0 0 0 0 rgba(16, 185, 129, 0.4);
  }
  70% {
    opacity: 0.7;
    box-shadow: 0 0 0 8px rgba(16, 185, 129, 0);
  }
  100% {
    opacity: 1;
    box-shadow: 0 0 0 0 rgba(16, 185, 129, 0);
  }
}

.proxy-fade-enter-active,
.proxy-fade-leave-active {
  transition: all 0.3s var(--ease-smooth);
}

.proxy-fade-enter-from,
.proxy-fade-leave-to {
  opacity: 0;
  transform: translateY(20px) scale(0.95);
}

/* Mobile */
@media (max-width: 1200px) {
  .stats-grid {
    grid-template-columns: repeat(1, 1fr);
  }

  .info-list {
    grid-template-columns: 1fr;
  }
}
</style>
