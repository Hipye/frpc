<template>
  <div class="overview-container">
    <!-- Status Stats -->
    <div class="stats-grid">
      <div class="stat-card primary-gradient">
        <div class="stat-content">
          <div class="stat-value">{{ statusList.length }}</div>
          <div class="stat-label">Total Proxies</div>
        </div>
        <div class="stat-icon-bg">
          <el-icon><Odometer /></el-icon>
        </div>
      </div>

      <div class="stat-card success-gradient">
        <div class="stat-content">
          <div class="stat-value">{{ activeCount }}</div>
          <div class="stat-label">Active Running</div>
        </div>
        <div class="stat-icon-bg">
          <el-icon><Check /></el-icon>
        </div>
      </div>

      <div
        class="stat-card"
        :class="errorCount > 0 ? 'danger-gradient' : 'neutral-card'"
      >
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

    <!-- Main List Section -->
    <div class="list-section">
      <div class="section-header">
        <div class="header-left">
          <h3>Active Proxies</h3>
          <span class="header-subtitle" :class="{ pulse: lastUpdatePulse }"
            >Real-time status of your tunnels • Last updated:
            {{ lastUpdateTime }}</span
          >
        </div>
        <div class="header-actions">
          <el-button @click="fetchData" :loading="loading" circle size="large">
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
          class="proxy-card"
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
                    <span class="name-suffix">
                      {{ getNameSuffix(getDisplayName(proxy.name)) }}
                    </span>
                  </div>
                  <div class="proxy-plugin" v-if="proxy.plugin">
                    Plugin: {{ proxy.plugin }}
                  </div>
                </div>
              </div>
            </div>

            <div class="card-body">
              <div class="info-list">
                <div class="info-item">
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
                <div class="info-item">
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

            <div class="error-msg" v-if="proxy.err">
              <el-icon><Warning /></el-icon>
              <span>{{ proxy.err }}</span>
            </div>
            <div class="card-footer">
              <div class="status-badge" :class="proxy.status">
                <span class="dot"></span>
                {{ proxy.status }}
              </div>
              <span class="protocol-badge">{{ proxy.type }}</span>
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
  height: 140px;
  border-radius: 24px;
  padding: 32px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  overflow: hidden;
  box-shadow: 0 10px 30px -10px rgba(0, 0, 0, 0.1);
  transition: transform 0.3s ease;
  animation: stats-pop 0.45s ease both;
}

.stat-card:hover {
  transform: translateY(-5px);
}

.stats-grid .stat-card:nth-child(2) {
  animation-delay: 0.05s;
}

.stats-grid .stat-card:nth-child(3) {
  animation-delay: 0.1s;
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
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-lighter);
  color: var(--el-text-color-primary);
}

.stat-content {
  position: relative;
  z-index: 2;
}

.stat-value {
  font-size: 48px;
  font-weight: 800;
  line-height: 1;
  margin-bottom: 8px;
}

.stat-label {
  font-size: 16px;
  font-weight: 500;
  opacity: 0.9;
}

.stat-icon-bg {
  position: absolute;
  right: -20px;
  bottom: -20px;
  font-size: 140px;
  opacity: 0.15;
  transform: rotate(-10deg);
  pointer-events: none;
}

/* List Section */
.list-section {
  display: flex;
  flex-direction: column;
  gap: 24px;
}

.section-header {
  display: flex;
  justify-content: space-between;
  align-items: flex-end;
}

.header-left h3 {
  font-size: 20px;
  margin-bottom: 4px;
}

.header-subtitle {
  color: var(--app-text-muted);
  font-size: 14px;
}

.header-subtitle.pulse {
  animation: subtitle-pulse 0.8s ease;
}

/* Proxy Grid */
.proxy-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(400px, 1fr));
  gap: 24px;
}

.proxy-card {
  background: var(--el-bg-color);
  border-radius: 20px;
  border: 1px solid var(--el-border-color-lighter);
  overflow: hidden;
  position: relative;
  transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  display: flex;
  height: 100%;
}

.proxy-card:hover {
  transform: translateY(-4px);
  box-shadow: 0 20px 40px -15px rgba(0, 0, 0, 0.1);
  border-color: var(--el-color-primary-light-7);
}

.card-status-bar {
  width: 6px;
  background: var(--el-fill-color-dark);
}

.is-active .card-status-bar {
  background: var(--el-color-success);
}

.has-error .card-status-bar {
  background: var(--el-color-danger);
}

.card-main {
  flex: 1;
  padding: 24px;
  display: flex;
  flex-direction: column;
  gap: 16px;
  min-width: 0;
}

.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
}

.proxy-identity {
  display: flex;
  gap: 12px;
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
  gap: 8px;
  min-width: 0;
  flex-wrap: wrap;
}

.proxy-name {
  font-weight: 700;
  font-size: 16px;
  color: var(--el-text-color-primary);
  white-space: normal;
  overflow-wrap: anywhere;
  word-break: break-word;
  white-space: normal;
  line-height: 1.4;
  max-width: 100%;
  flex: 1;
}

.name-suffix {
  font-size: 11px;
  color: var(--el-text-color-secondary);
  background: var(--el-fill-color-lighter);
  padding: 2px 6px;
  border-radius: 6px;
  letter-spacing: 0.04em;
  flex-shrink: 0;
  align-self: flex-start;
}

.proxy-plugin {
  font-size: 12px;
  color: var(--el-color-primary);
  margin-top: 2px;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.status-badge {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 11px;
  font-weight: 700;
  padding: 4px 10px;
  border-radius: 6px;
  background: var(--el-fill-color-light);
  color: var(--el-text-color-secondary);
  text-transform: uppercase;
  flex-shrink: 0;
}

.status-badge .dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background-color: currentColor;
}

.status-badge.running {
  background: var(--el-color-success-light-9);
  color: var(--el-color-success);
}

.status-badge.running .dot {
  box-shadow: 0 0 0 2px var(--el-color-success-light-8);
  animation: pulse 2s infinite;
}

@keyframes stats-pop {
  0% {
    opacity: 0;
    transform: translateY(8px);
  }
  100% {
    opacity: 1;
    transform: translateY(0);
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
    box-shadow: 0 0 0 6px rgba(16, 185, 129, 0);
  }
  100% {
    opacity: 1;
    box-shadow: 0 0 0 0 rgba(16, 185, 129, 0);
  }
}

.proxy-fade-enter-active,
.proxy-fade-leave-active {
  transition: all 0.25s ease;
}

.proxy-fade-enter-from,
.proxy-fade-leave-to {
  opacity: 0;
  transform: translateY(6px);
}

.info-list {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 12px;
}

.info-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 14px;
  background: var(--el-fill-color-lighter);
  border-radius: 8px;
  gap: 16px;
}

.value-wrapper {
  flex: 1;
  min-width: 0;
  text-align: right;
}

.label {
  font-size: 12px;
  color: var(--el-text-color-secondary);
  font-weight: 500;
  flex-shrink: 0;
}

.value {
  font-family: var(--font-mono);
  font-size: 13px;
  color: var(--el-text-color-primary);
  font-weight: 600;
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
  gap: 8px;
  color: var(--el-color-danger);
  font-size: 12px;
  background: var(--el-color-danger-light-9);
  padding: 8px 12px;
  border-radius: 6px;
  line-height: 1.4;
}

.card-footer {
  display: flex;
  align-items: center;
  gap: 8px;
  padding-top: 4px;
}

.protocol-badge {
  font-size: 11px;
  font-weight: 700;
  color: var(--el-text-color-secondary);
  background: var(--el-fill-color-light);
  padding: 4px 8px;
  border-radius: 6px;
  text-transform: uppercase;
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
