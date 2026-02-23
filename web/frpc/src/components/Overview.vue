<template>
  <div class="overview-container">
    <div class="section-header animate-slide-in-up">
      <h1 class="text-gradient">Proxy Status</h1>
      <p class="section-subtitle">Monitor and manage your frp proxy tunnels</p>
    </div>

    <div class="stats-grid">
      <div class="stat-card stagger-item delay-100">
        <div class="stat-icon">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 19v-6a2 2 0 00-2-2H5a2 2 0 00-2 2v6a2 2 0 002 2h2a2 2 0 002-2zm0 0V9a2 2 0 012-2h2a2 2 0 012 2v10m-6 0a2 2 0 002 2h2a2 2 0 002-2m0 0V5a2 2 0 012-2h2a2 2 0 012 2v14a2 2 0 01-2 2h-2a2 2 0 01-2-2z" />
          </svg>
        </div>
        <div class="stat-content">
          <div class="stat-value"><AnimatedNumber :value="statusList.length" :duration="800" /></div>
          <div class="stat-label">Total Proxies</div>
        </div>
      </div>

      <div class="stat-card success stagger-item delay-200">
        <div class="stat-icon">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7" />
          </svg>
        </div>
        <div class="stat-content">
          <div class="stat-value"><AnimatedNumber :value="activeCount" :duration="800" /></div>
          <div class="stat-label">Active</div>
        </div>
      </div>

      <div class="stat-card stagger-item delay-300" :class="errorCount > 0 ? 'error' : 'neutral'">
        <div class="stat-icon">
          <svg v-if="errorCount > 0" viewBox="0 0 24 24" fill="none" stroke="currentColor">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
          </svg>
          <svg v-else viewBox="0 0 24 24" fill="none" stroke="currentColor">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" />
          </svg>
        </div>
        <div class="stat-content">
          <div class="stat-value"><AnimatedNumber :value="errorCount" :duration="800" /></div>
          <div class="stat-label">Errors</div>
        </div>
      </div>
    </div>

    <div class="proxies-section">
      <div class="section-actions">
        <span class="last-update" :class="{ pulse: lastUpdatePulse }">
          Last updated: {{ lastUpdateTime }}
        </span>
        <button
          class="btn-refresh cursor-pointer"
          @click="fetchData"
          :disabled="loading"
        >
          <svg v-if="!loading" viewBox="0 0 24 24" fill="none" stroke="currentColor" width="18" height="18">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
          </svg>
          <svg v-else viewBox="0 0 24 24" fill="none" stroke="currentColor" width="18" height="18" class="animate-spin">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" />
          </svg>
          Refresh
        </button>
      </div>

      <div v-if="statusList.length > 0" class="proxies-grid">
        <div
          v-for="(proxy, index) in statusList"
          :key="proxy.name"
          class="proxy-card stagger-item"
          :class="{
            'running': proxy.status === 'running',
            'error': proxy.err,
          }"
          :style="{ animationDelay: `${Math.min(index * 0.1, 0.8)}s` }"
        >
          <div class="proxy-status-indicator"></div>

          <div class="proxy-header">
            <div class="proxy-name">{{ getDisplayName(proxy.name) }}</div>
            <div class="proxy-type">{{ proxy.type }}</div>
          </div>

          <div class="proxy-info">
            <div class="info-row">
              <span class="info-label">Local</span>
              <span class="info-value mono">{{ proxy.local_addr }}</span>
            </div>
            <div class="info-row">
              <span class="info-label">Remote</span>
              <span class="info-value mono">{{ proxy.remote_addr }}</span>
            </div>
          </div>

          <div v-if="proxy.plugin" class="proxy-plugin">
            <span class="plugin-label">Plugin</span>
            <span class="plugin-value mono">{{ proxy.plugin }}</span>
          </div>

          <div v-if="proxy.err" class="proxy-error">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" width="16" height="16">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" />
            </svg>
            <span>{{ proxy.err }}</span>
          </div>

          <div class="proxy-footer">
            <div class="status-badge" :class="proxy.status">
              <span class="status-dot"></span>
              {{ proxy.status }}
            </div>
          </div>
        </div>
      </div>

      <div v-else class="empty-state stagger-item">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" width="64" height="64">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" d="M19 11H5m14 0a2 2 0 012 2v6a2 2 0 01-2 2H5a2 2 0 01-2-2v-6a2 2 0 012-2m14 0V9a2 2 0 00-2-2M5 11V9a2 2 0 012-2m0 0V5a2 2 0 012-2h6a2 2 0 012 2v2M7 7h10" />
        </svg>
        <h3>No Proxies Found</h3>
        <p>Configure your proxies in the Profiles or Configure sections</p>
      </div>
    </div>


  </div>
</template>

<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue'
import { ElMessage } from 'element-plus'
import AnimatedNumber from './AnimatedNumber.vue'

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
const lastUpdateTime = ref('--:--:--')
const lastUpdatePulse = ref(false)
let updateTimer: ReturnType<typeof setInterval> | null = null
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

const fetchData = async () => {
  loading.value = true
  try {
    const response = await fetch('/api/status', { credentials: 'include' })
    const json = await response.json()

    const list: ProxyStatus[] = []
    for (const key in json) {
      for (const ps of json[key]) {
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
  } catch (err) {
    ElMessage({
      showClose: true,
      message: `Get status info from frpc failed: ${err}`,
      type: 'error',
    })
  } finally {
    loading.value = false
  }
}

const startAutoUpdate = () => {
  fetchData()
  updateTimer = setInterval(() => {
    fetchData()
  }, 5000)
}

const stopAutoUpdate = () => {
  if (updateTimer) {
    clearInterval(updateTimer)
    updateTimer = null
  }
}

onMounted(() => {
  startAutoUpdate()
})

onUnmounted(() => {
  stopAutoUpdate()
  if (lastUpdateTimer) {
    clearTimeout(lastUpdateTimer)
  }
})
</script>

<style scoped>
.overview-container {
  display: flex;
  flex-direction: column;
  gap: 48px;
  padding: 40px 24px;
  max-width: 1400px;
  margin: 0 auto;
  width: 100%;
  box-sizing: border-box;
}

.section-header {
  text-align: left;
}

.section-header h1 {
  font-size: clamp(32px, 5vw, 42px);
  font-weight: 800;
  margin-bottom: 12px;
}

.section-subtitle {
  color: var(--app-text-muted);
  font-size: 16px;
  margin: 0;
}

.stats-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  gap: 20px;
}

.stat-card {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 24px;
  background: var(--card-bg);
  border: 1px solid var(--card-border);
  border-radius: 12px;
  transition: all 0.3s var(--ease-smooth);
}

.stat-card:hover {
  border-color: var(--neon-green);
  transform: translateY(-2px) scale(1.02);
  box-shadow: 0 8px 24px var(--neon-green-glow);
  background: rgba(57, 255, 20, 0.08);
}

.stat-card.success {
  border-color: rgba(34, 197, 94, 0.2);
}

.stat-card.success:hover {
  border-color: #22c55e;
  background: rgba(34, 197, 94, 0.15);
  box-shadow: 0 8px 24px rgba(34, 197, 94, 0.3);
}

.stat-card.error {
  border-color: rgba(239, 68, 68, 0.2);
}

.stat-card.error:hover {
  border-color: #ef4444;
  background: rgba(239, 68, 68, 0.15);
  box-shadow: 0 8px 24px rgba(239, 68, 68, 0.3);
}

.stat-card.neutral {
  border-color: var(--card-border);
}

.stat-card.neutral:hover {
  background: rgba(255, 255, 255, 0.05);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.3);
}

.stat-icon {
  width: 48px;
  height: 48px;
  border-radius: 10px;
  background: var(--neon-green-dim);
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--neon-green);
  flex-shrink: 0;
}

.stat-card.success .stat-icon {
  background: rgba(34, 197, 94, 0.15);
  color: #22c55e;
}

.stat-card.error .stat-icon {
  background: rgba(239, 68, 68, 0.15);
  color: #ef4444;
}

.stat-icon svg {
  width: 24px;
  height: 24px;
}

.stat-content {
  flex: 1;
}

.stat-value {
  font-size: 36px;
  font-weight: 800;
  line-height: 1;
  margin-bottom: 4px;
  color: var(--app-text-color);
}

.stat-label {
  font-size: 13px;
  color: var(--app-text-muted);
  font-weight: 500;
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.proxies-section {
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.section-actions {
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex-wrap: wrap;
  gap: 16px;
}

.last-update {
  font-size: 13px;
  color: var(--app-text-muted);
}

.last-update.pulse {
  color: var(--neon-green);
  background: var(--neon-green-dim);
  padding: 4px 12px;
  border-radius: 6px;
  animation: text-pulse 1s var(--ease-smooth);
}

.btn-refresh {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 10px 20px;
  background: transparent;
  border: 1px solid var(--card-border);
  border-radius: 8px;
  color: var(--app-text-color);
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.3s var(--ease-smooth);
}

.btn-refresh:hover:not(:disabled) {
  border-color: var(--neon-green);
  color: var(--neon-green);
  background: var(--neon-green-dim);
}

.btn-refresh:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.proxies-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
  gap: 20px;
}

.proxy-card {
  position: relative;
  padding: 4px;
  background: var(--card-bg);
  border: 1px solid var(--card-border);
  border-radius: 12px;
  transition: all 0.3s var(--ease-smooth);
  overflow: hidden;
}

.proxy-card:hover {
  border-color: var(--neon-green);
  transform: translateY(-4px) scale(1.02);
  box-shadow: 0 12px 32px var(--neon-green-glow);
  background: rgba(57, 255, 20, 0.05);
}

.proxy-card.running {
  border-color: rgba(34, 197, 94, 0.2);
}

.proxy-card.running:hover {
  border-color: #22c55e;
  box-shadow: 0 12px 32px rgba(34, 197, 94, 0.3);
  background: rgba(34, 197, 94, 0.1);
}

.proxy-card.error {
  border-color: rgba(239, 68, 68, 0.2);
}

.proxy-card.error:hover {
  border-color: #ef4444;
  box-shadow: 0 12px 32px rgba(239, 68, 68, 0.3);
  background: rgba(239, 68, 68, 0.1);
}

.proxy-status-indicator {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  height: 3px;
  background: var(--app-text-muted);
  transition: all 0.3s var(--ease-smooth);
}

.proxy-card.running .proxy-status-indicator {
  background: #22c55e;
  box-shadow: 0 0 10px rgba(34, 197, 94, 0.5);
}

.proxy-card.error .proxy-status-indicator {
  background: #ef4444;
  box-shadow: 0 0 10px rgba(239, 68, 68, 0.5);
}

.proxy-header {
  padding: 20px;
  display: flex;
  justify-content: space-between;
  align-items: flex-start;
  gap: 12px;
}

.proxy-name {
  font-size: 16px;
  font-weight: 700;
  color: var(--app-text-color);
  word-break: break-word;
  flex: 1;
}

.proxy-type {
  font-size: 12px;
  font-weight: 600;
  color: var(--app-text-muted);
  padding: 4px 10px;
  background: rgba(255, 255, 255, 0.03);
  border-radius: 6px;
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.proxy-info {
  padding: 0 20px 16px;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.info-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
}

.info-label {
  font-size: 12px;
  color: var(--app-text-muted);
  font-weight: 500;
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.info-value {
  font-size: 13px;
  color: var(--app-text-color);
  font-weight: 600;
}

.proxy-plugin {
  padding: 12px 20px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  background: rgba(57, 255, 20, 0.05);
  border-top: 1px solid rgba(57, 255, 20, 0.1);
  border-bottom: 1px solid rgba(57, 255, 20, 0.1);
}

.plugin-label {
  font-size: 12px;
  color: var(--neon-green);
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.05em;
}

.plugin-value {
  font-size: 13px;
  color: var(--app-text-color);
  font-weight: 600;
}

.proxy-error {
  padding: 12px 20px;
  display: flex;
  align-items: flex-start;
  gap: 10px;
  color: #ef4444;
  font-size: 13px;
  background: rgba(239, 68, 68, 0.1);
  border-top: 1px solid rgba(239, 68, 68, 0.2);
  font-weight: 500;
}

.proxy-error svg {
  flex-shrink: 0;
  margin-top: 2px;
}

.proxy-footer {
  padding: 16px 20px;
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.status-badge {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  font-size: 11px;
  font-weight: 700;
  padding: 6px 14px;
  border-radius: 8px;
  text-transform: uppercase;
  letter-spacing: 0.05em;
  background: rgba(255, 255, 255, 0.03);
  color: var(--app-text-muted);
  transition: all 0.3s var(--ease-smooth);
}

.status-badge:hover {
  transform: scale(1.05);
}

.status-badge.running {
  background: rgba(34, 197, 94, 0.15);
  color: #22c55e;
}

.proxy-card:not(.running) .status-badge:hover {
  background: rgba(239, 68, 68, 0.2);
  color: #ef4444;
}

.proxy-card.running .status-badge:hover {
  background: rgba(34, 197, 94, 0.3);
  color: #22c55e;
  box-shadow: 0 0 12px rgba(34, 197, 94, 0.4);
}

.status-badge .status-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background-color: currentColor;
}

.status-badge.running .status-dot {
  animation: pulse-dot 2s infinite, flowGlow 1.5s ease-in-out infinite;
}

@keyframes flowGlow {
  0%, 100% {
    box-shadow: 0 0 8px rgba(34, 197, 94, 0.4), 0 0 0 0 rgba(34, 197, 94, 0.4);
  }
  50% {
    box-shadow: 0 0 16px rgba(34, 197, 94, 0.8), 0 0 10px 2px rgba(34, 197, 94, 0.2);
  }
}

.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 80px 20px;
  background: var(--card-bg);
  border: 1px dashed var(--card-border);
  border-radius: 12px;
  color: var(--app-text-muted);
}

.empty-state svg {
  margin-bottom: 16px;
  opacity: 0.5;
}

.empty-state h3 {
  color: var(--app-text-color);
  font-size: 18px;
  margin-bottom: 8px;
}

.empty-state p {
  font-size: 14px;
  margin: 0;
}

@keyframes text-pulse {
  0%, 100% {
    opacity: 1;
  }
  50% {
    opacity: 0.6;
  }
}

@keyframes pulse-dot {
  0%, 100% {
    box-shadow: 0 0 0 0 rgba(34, 197, 94, 0.7);
  }
  70% {
    box-shadow: 0 0 0 6px rgba(34, 197, 94, 0);
  }
}

.animate-spin {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  from {
    transform: rotate(0deg);
  }
  to {
    transform: rotate(360deg);
  }
}

@media (max-width: 768px) {
  .overview-container {
    padding: 24px 16px;
    gap: 32px;
  }

  .section-actions {
    flex-direction: column;
    align-items: flex-start;
  }

  .btn-refresh {
    width: 100%;
    justify-content: center;
  }

  .proxies-grid {
    grid-template-columns: 1fr;
  }

  .info-row {
    flex-direction: column;
    align-items: flex-start;
    gap: 4px;
  }
}
</style>
