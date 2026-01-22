<template>
  <div class="overview-container">
    <!-- Status Summary -->
    <div class="stats-grid">
      <div class="stat-card total">
        <div class="stat-icon">
          <el-icon><Odometer /></el-icon>
        </div>
        <div class="stat-info">
          <div class="stat-value">{{ statusList.length }}</div>
          <div class="stat-label">Total Proxies</div>
        </div>
      </div>
      <div class="stat-card active">
        <div class="stat-icon">
          <el-icon><Check /></el-icon>
        </div>
        <div class="stat-info">
          <div class="stat-value">{{ activeCount }}</div>
          <div class="stat-label">Active</div>
        </div>
      </div>
      <div class="stat-card error" v-if="errorCount > 0">
        <div class="stat-icon">
          <el-icon><Warning /></el-icon>
        </div>
        <div class="stat-info">
          <div class="stat-value">{{ errorCount }}</div>
          <div class="stat-label">Errors</div>
        </div>
      </div>
    </div>

    <!-- Controls -->
    <div class="section-header">
      <div class="title-group">
        <h3>Proxy List</h3>
        <el-tag effect="plain" round class="count-tag">{{ statusList.length }} items</el-tag>
      </div>
      <div class="actions">
        <el-button @click="fetchData" circle plain>
          <el-icon><Refresh /></el-icon>
        </el-button>
      </div>
    </div>

    <!-- Proxy Grid -->
    <div class="proxy-grid" v-if="statusList.length > 0">
      <div 
        v-for="proxy in statusList" 
        :key="proxy.name" 
        class="proxy-card"
        :class="{ 'is-running': proxy.status === 'running', 'has-error': proxy.err }"
      >
        <div class="card-header">
          <div class="proxy-name-group">
            <div class="status-indicator"></div>
            <span class="proxy-name">{{ proxy.name }}</span>
          </div>
          <el-tag size="small" :type="getTypeTag(proxy.type)">{{ proxy.type }}</el-tag>
        </div>
        
        <div class="card-body">
          <div class="info-item">
            <span class="label">Local</span>
            <span class="value mono">{{ proxy.local_addr }}</span>
          </div>
          <div class="info-item">
            <span class="label">Remote</span>
            <span class="value mono">{{ proxy.remote_addr }}</span>
          </div>
          <div class="info-item" v-if="proxy.plugin">
            <span class="label">Plugin</span>
            <span class="value">{{ proxy.plugin }}</span>
          </div>
        </div>

        <div class="card-footer" v-if="proxy.err">
          <el-alert
            :title="proxy.err"
            type="error"
            :closable="false"
            show-icon
            class="error-alert"
          />
        </div>
        <div class="card-footer" v-else>
           <span class="status-text">{{ proxy.status }}</span>
        </div>
      </div>
    </div>

    <el-empty v-else description="No proxies found" />
  </div>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { ElMessage } from 'element-plus'
import { Odometer, Check, Warning, Refresh } from '@element-plus/icons-vue'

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

const activeCount = computed(() => statusList.value.filter(p => p.status === 'running').length)
const errorCount = computed(() => statusList.value.filter(p => p.err).length)

const getTypeTag = (type: string) => {
  const map: Record<string, string> = {
    tcp: '',
    udp: 'warning',
    http: 'success',
    https: 'success',
    stcp: 'danger',
    xtcp: 'info'
  }
  return map[type] || 'info'
}

const fetchData = () => {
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
    })
    .catch((err) => {
      ElMessage({
        showClose: true,
        message: 'Get status info from frpc failed! ' + err,
        type: 'warning',
      })
    })
}

fetchData()
</script>

<style scoped>
.overview-container {
  display: flex;
  flex-direction: column;
  gap: 32px;
}

/* Stats Grid */
.stats-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(240px, 1fr));
  gap: 24px;
}

.stat-card {
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-lighter);
  border-radius: 16px;
  padding: 24px;
  display: flex;
  align-items: center;
  gap: 20px;
  transition: transform 0.2s, box-shadow 0.2s;
}

.stat-card:hover {
  transform: translateY(-2px);
  box-shadow: 0 10px 20px -10px rgba(0, 0, 0, 0.1);
}

.stat-icon {
  width: 56px;
  height: 56px;
  border-radius: 14px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 28px;
  background: var(--el-fill-color-light);
  color: var(--el-text-color-secondary);
}

.stat-card.total .stat-icon {
  background: var(--el-color-primary-light-9);
  color: var(--el-color-primary);
}

.stat-card.active .stat-icon {
  background: var(--el-color-success-light-9);
  color: var(--el-color-success);
}

.stat-card.error .stat-icon {
  background: var(--el-color-danger-light-9);
  color: var(--el-color-danger);
}

.stat-info {
  display: flex;
  flex-direction: column;
}

.stat-value {
  font-size: 32px;
  font-weight: 700;
  line-height: 1.1;
  color: var(--el-text-color-primary);
}

.stat-label {
  color: var(--el-text-color-secondary);
  font-size: 14px;
  margin-top: 4px;
}

/* Section Header */
.section-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 0 4px;
}

.title-group {
  display: flex;
  align-items: center;
  gap: 12px;
}

.section-header h3 {
  font-size: 18px;
  margin: 0;
  color: var(--el-text-color-primary);
}

.count-tag {
  background: transparent;
  border-color: var(--el-border-color);
  color: var(--el-text-color-secondary);
}

/* Proxy Grid */
.proxy-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(340px, 1fr));
  gap: 24px;
}

.proxy-card {
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-lighter);
  border-radius: 16px;
  padding: 20px;
  display: flex;
  flex-direction: column;
  gap: 16px;
  transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  position: relative;
  overflow: hidden;
}

.proxy-card:hover {
  border-color: var(--el-color-primary-light-5);
  transform: translateY(-4px);
  box-shadow: 0 12px 24px -10px rgba(0, 0, 0, 0.1);
}

.proxy-card.is-running:hover {
  border-color: var(--el-color-success-light-5);
  box-shadow: 0 12px 24px -10px rgba(103, 194, 58, 0.15);
}

.proxy-card.has-error {
  border-color: var(--el-color-danger-light-5);
}

.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.proxy-name-group {
  display: flex;
  align-items: center;
  gap: 10px;
}

.status-indicator {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--el-text-color-disabled);
  box-shadow: 0 0 0 2px var(--el-bg-color);
}

.is-running .status-indicator {
  background: var(--el-color-success);
  box-shadow: 0 0 0 4px var(--el-color-success-light-9);
}

.has-error .status-indicator {
  background: var(--el-color-danger);
}

.proxy-name {
  font-weight: 600;
  font-size: 16px;
  color: var(--el-text-color-primary);
}

.card-body {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.info-item {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 13px;
}

.info-item .label {
  color: var(--el-text-color-secondary);
}

.info-item .value {
  color: var(--el-text-color-primary);
  text-align: right;
  max-width: 200px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.value.mono {
  font-family: var(--font-mono);
  background: var(--el-fill-color-light);
  padding: 2px 6px;
  border-radius: 4px;
}

.card-footer {
  margin-top: auto;
  padding-top: 12px;
  border-top: 1px solid var(--el-border-color-lighter);
  display: flex;
  align-items: center;
}

.status-text {
  font-size: 12px;
  color: var(--el-text-color-secondary);
  text-transform: uppercase;
  letter-spacing: 0.05em;
  font-weight: 600;
}

.is-running .status-text {
  color: var(--el-color-success);
}

.error-alert {
  width: 100%;
  padding: 8px;
}

/* Animations */
@keyframes pulse {
  0% { box-shadow: 0 0 0 0 rgba(103, 194, 58, 0.4); }
  70% { box-shadow: 0 0 0 6px rgba(103, 194, 58, 0); }
  100% { box-shadow: 0 0 0 0 rgba(103, 194, 58, 0); }
}

.is-running .status-indicator {
  animation: pulse 2s infinite;
}
</style>
