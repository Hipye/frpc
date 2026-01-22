<template>
  <div class="profiles-container">
    <div class="header-actions">
      <div class="title-section">
        <h2>配置管理</h2>
        <span class="subtitle">管理您的 frpc 配置文件</span>
      </div>
      <el-button type="primary" @click="showCreateDialog" size="large">
        <el-icon class="el-icon--left"><Plus /></el-icon> 新建配置
      </el-button>
    </div>

    <el-empty
      v-if="profiles.length === 0"
      description="暂无配置文件，请点击右上角创建"
    ></el-empty>

    <el-row :gutter="24" v-else>
      <el-col
        :xs="24"
        :sm="12"
        :md="12"
        :lg="8"
        :xl="6"
        v-for="profile in profiles"
        :key="profile.name"
      >
        <el-card
          class="profile-card"
          :class="{ 'active-profile': profile.isActive }"
          shadow="hover"
        >
          <template #header>
            <div class="card-header">
              <div class="header-left">
                <el-icon class="profile-icon"><Document /></el-icon>
                <span class="profile-name" :title="profile.name">{{
                  profile.name
                }}</span>
              </div>
              <el-tag
                v-if="profile.isActive"
                type="success"
                effect="dark"
                round
                size="small"
              >
                运行中
              </el-tag>
              <el-tag v-else type="info" size="small" round effect="plain"
                >未运行</el-tag
              >
            </div>
          </template>

          <div class="profile-content">
            <div class="info-row">
              <span class="label">
                <el-icon><Connection /></el-icon> 服务器地址
              </span>
              <span class="value server-addr">
                {{ profile.serverAddr || '未设置' }}:{{
                  profile.serverPort || 7000
                }}
              </span>
            </div>

            <div class="info-row">
              <span class="label">
                <el-icon><Clock /></el-icon> 修改时间
              </span>
              <span class="value">{{ formatDate(profile.lastModified) }}</span>
            </div>

            <div class="info-row" v-if="profile.isActive">
              <span class="label">
                <el-icon><Monitor /></el-icon> 代理状态
              </span>
              <span class="value">
                <el-tag
                  size="small"
                  :type="profile.connected ? 'success' : 'danger'"
                  effect="plain"
                >
                  {{ profile.connected ? '已连接' : '断开' }}
                </el-tag>
                <span style="margin-left: 8px">
                  {{ profile.activeProxies || 0 }} /
                  {{ profile.proxyCount || 0 }}
                </span>
              </span>
            </div>
          </div>

          <div class="card-actions">
            <el-tooltip content="启动此配置" placement="top">
              <el-button
                type="success"
                circle
                :disabled="profile.isActive"
                @click="activateProfile(profile.name)"
                plain
              >
                <el-icon><VideoPlay /></el-icon>
              </el-button>
            </el-tooltip>

            <el-tooltip content="编辑配置" placement="top">
              <el-button
                type="primary"
                circle
                @click="editProfile(profile)"
                plain
              >
                <el-icon><Edit /></el-icon>
              </el-button>
            </el-tooltip>

            <el-tooltip content="删除配置" placement="top">
              <el-button
                type="danger"
                circle
                :disabled="profile.isActive"
                @click="deleteProfile(profile.name)"
                plain
              >
                <el-icon><Delete /></el-icon>
              </el-button>
            </el-tooltip>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <!-- Create/Edit Dialog -->
    <el-dialog
      v-model="dialogVisible"
      :title="dialogMode === 'create' ? '新建配置' : '编辑配置'"
      width="60%"
      destroy-on-close
    >
      <el-form :model="currentProfile" label-position="top">
        <el-form-item label="配置名称" v-if="dialogMode === 'create'">
          <el-input
            v-model="currentProfile.name"
            placeholder="例如: company-server"
          ></el-input>
        </el-form-item>

        <el-form-item label="配置内容">
          <div class="editor-actions">
            <el-button size="small" @click="triggerImport">
              <el-icon class="el-icon--left"><Upload /></el-icon> 导入文件
            </el-button>
            <input
              type="file"
              ref="fileInput"
              style="display: none"
              accept=".toml,.ini,.json,.yaml,.yml"
              @change="handleFileImport"
            />
          </div>
          <el-input
            v-model="currentProfile.content"
            type="textarea"
            :rows="15"
            font-family="monospace"
            placeholder="在此粘贴您的 frpc 配置内容..."
            class="code-editor"
          ></el-input>
        </el-form-item>
      </el-form>

      <template #footer>
        <span class="dialog-footer">
          <el-button @click="dialogVisible = false">取消</el-button>
          <el-button type="primary" @click="saveProfile">保存</el-button>
        </span>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import {
  Plus,
  VideoPlay,
  Edit,
  Delete,
  Document,
  Connection,
  Clock,
  Upload,
} from '@element-plus/icons-vue'

defineOptions({
  name: 'ProfilesPage',
})

interface Profile {
  name: string
  serverAddr: string
  serverPort: number
  lastModified: string
  isActive: boolean
  connected?: boolean
  activeProxies?: number
  proxyCount?: number
  content?: string
}

const profiles = ref<Profile[]>([])
const dialogVisible = ref(false)
const dialogMode = ref<'create' | 'edit'>('create')
const currentProfile = ref({ name: '', content: '' })
const fileInput = ref<HTMLInputElement | null>(null)

const formatDate = (dateStr: string) => {
  return new Date(dateStr).toLocaleString()
}

const ensureUniqueName = (baseName: string) => {
  const existingNames = new Set(profiles.value.map((profile) => profile.name))
  const normalized = baseName.trim() || 'profile'
  if (!existingNames.has(normalized)) {
    return normalized
  }
  let index = 1
  let candidate = `${normalized}-${index}`
  while (existingNames.has(candidate)) {
    index += 1
    candidate = `${normalized}-${index}`
  }
  return candidate
}

const fetchProfiles = async () => {
  try {
    const res = await fetch('/api/profiles')
    if (res.ok) {
      profiles.value = await res.json()
    }
  } catch (error) {
    ElMessage.error('Failed to fetch profiles')
  }
}

const showCreateDialog = () => {
  dialogMode.value = 'create'
  currentProfile.value = {
    name: '',
    content: `# frpc.toml
serverAddr = "127.0.0.1"
serverPort = 7000

[[proxies]]
name = "test-tcp"
type = "tcp"
localIP = "127.0.0.1"
localPort = 22
remotePort = 6000
`,
  }
  dialogVisible.value = true
}

const editProfile = async (profile: Profile) => {
  try {
    const res = await fetch(`/api/profiles/${profile.name}`)
    if (res.ok) {
      const content = await res.text()
      dialogMode.value = 'edit'
      currentProfile.value = { name: profile.name, content }
      dialogVisible.value = true
    } else {
      ElMessage.error('Failed to load profile content')
    }
  } catch (error) {
    ElMessage.error('Network error')
  }
}

const triggerImport = () => {
  fileInput.value?.click()
}

const handleFileImport = (event: Event) => {
  const target = event.target as HTMLInputElement
  if (target.files && target.files.length > 0) {
    const file = target.files[0]
    const reader = new FileReader()
    reader.onload = (e) => {
      if (e.target?.result) {
        currentProfile.value.content = e.target.result as string
        // If creating and name is empty, try to guess from filename
        if (dialogMode.value === 'create' && !currentProfile.value.name) {
          const name = file.name.split('.')[0]
          currentProfile.value.name = ensureUniqueName(name)
        }
      }
    }
    reader.readAsText(file)
    target.value = ''
  }
}

const saveProfile = async () => {
  if (!currentProfile.value.name || !currentProfile.value.content) {
    ElMessage.warning('Name and content are required')
    return
  }

  const url =
    dialogMode.value === 'create'
      ? '/api/profiles'
      : `/api/profiles/${currentProfile.value.name}`

  const method = dialogMode.value === 'create' ? 'POST' : 'PUT'

  try {
    const headers: Record<string, string> = {}
    let body = currentProfile.value.content

    if (dialogMode.value === 'create') {
      headers['Content-Type'] = 'application/json'
      body = JSON.stringify({
        name: currentProfile.value.name,
        content: currentProfile.value.content,
      })
    }

    const res = await fetch(url, {
      method,
      headers,
      body,
    })

    if (res.ok) {
      ElMessage.success('Profile saved successfully')
      dialogVisible.value = false
      fetchProfiles()
    } else {
      const err = await res.text()
      ElMessage.error('Failed to save: ' + err)
    }
  } catch (error) {
    ElMessage.error('Network error')
  }
}

const deleteProfile = (name: string) => {
  ElMessageBox.confirm(
    `Are you sure you want to delete profile "${name}"?`,
    'Warning',
    {
      confirmButtonText: 'Delete',
      cancelButtonText: 'Cancel',
      type: 'warning',
    },
  ).then(async () => {
    try {
      const res = await fetch(`/api/profiles/${name}`, { method: 'DELETE' })
      if (res.ok) {
        ElMessage.success('Profile deleted')
        fetchProfiles()
      } else {
        const err = await res.text()
        ElMessage.error('Failed to delete: ' + err)
      }
    } catch (error) {
      ElMessage.error('Network error')
    }
  })
}

const activateProfile = async (name: string) => {
  try {
    const res = await fetch(`/api/profiles/${name}/activate`, {
      method: 'POST',
    })
    if (res.ok) {
      ElMessage.success('Profile activated')
      fetchProfiles()
    } else {
      const err = await res.text()
      ElMessage.error('Failed to activate: ' + err)
    }
  } catch (error) {
    ElMessage.error('Network error')
  }
}

onMounted(() => {
  fetchProfiles()
})
</script>

<style scoped>
.profiles-container {
  padding: 24px;
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-lighter);
  border-radius: 14px;
}

.header-actions {
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex-wrap: wrap;
  gap: 16px;
  margin-bottom: 32px;
  padding-bottom: 16px;
  border-bottom: 1px solid var(--el-border-color-lighter);
}

.title-section h2 {
  margin: 0;
  font-size: 24px;
  color: var(--el-text-color-primary);
}

.subtitle {
  color: var(--el-text-color-secondary);
  font-size: 14px;
  margin-top: 4px;
  display: block;
}

.profile-card {
  margin-bottom: 24px;
  transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  border: 1px solid var(--el-border-color-lighter);
  border-radius: 12px;
  background: var(--el-bg-color);
}

.profile-card:hover {
  transform: translateY(-4px);
  box-shadow: 0 12px 32px rgba(0, 0, 0, 0.08);
}

.active-profile {
  border: 1px solid var(--el-color-success);
  background-color: var(--el-color-success-light-9);
}

.active-profile :deep(.el-card__header) {
  background-color: var(--el-color-success-light-8);
  border-bottom-color: var(--el-color-success);
}

.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 8px;
  overflow: hidden;
}

.profile-icon {
  color: var(--el-color-primary);
}

.active-profile .profile-icon {
  color: #67c23a;
}

.profile-name {
  font-weight: 600;
  font-size: 16px;
  color: var(--el-text-color-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.profile-content {
  padding: 8px 0;
}

.info-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 12px;
  font-size: 14px;
  color: var(--el-text-color-regular);
}

.info-row:last-child {
  margin-bottom: 0;
}

.label {
  display: flex;
  align-items: center;
  gap: 6px;
  color: var(--el-text-color-secondary);
}

.value {
  font-family: 'Monaco', 'Menlo', 'Ubuntu Mono', monospace;
  font-weight: 500;
}

.server-addr {
  color: var(--el-color-primary);
  background: var(--el-color-primary-light-9);
  padding: 2px 6px;
  border-radius: 4px;
}

.active-profile .server-addr {
  color: var(--el-color-success);
  background: var(--el-color-success-light-8);
}

.card-actions {
  display: flex;
  justify-content: flex-end;
  gap: 12px;
  margin-top: 16px;
  padding-top: 16px;
  border-top: 1px dashed var(--el-border-color-lighter);
}

.active-profile .card-actions {
  border-top-color: var(--el-color-success-light-7);
}

.editor-actions {
  margin-bottom: 12px;
  display: flex;
  justify-content: flex-end;
}

.code-editor :deep(.el-textarea__inner) {
  font-family: 'Monaco', 'Menlo', 'Ubuntu Mono', monospace;
  background-color: var(--el-fill-color-light);
  color: var(--el-text-color-primary);
  line-height: 1.5;
}

@media (max-width: 768px) {
  .profiles-container {
    padding: 16px;
  }
}
</style>
