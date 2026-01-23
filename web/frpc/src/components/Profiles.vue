<template>
  <div class="profiles-container">
    <div class="header-actions">
      <div class="title-section">
        <h2>Profiles</h2>
        <span class="subtitle">Manage your frpc configurations</span>
      </div>
      <el-button
        type="primary"
        @click="showCreateDialog"
        size="large"
        class="create-btn"
      >
        <el-icon class="el-icon--left"><Plus /></el-icon> New Profile
      </el-button>
    </div>

    <el-empty
      v-if="profiles.length === 0"
      description="No profiles found. Create one to get started."
    >
      <el-button type="primary" @click="showCreateDialog"
        >Create Profile</el-button
      >
    </el-empty>

    <div class="profiles-grid" v-else>
      <div
        v-for="profile in profiles"
        :key="profile.name"
        class="profile-card"
        :class="{ 'active-profile': profile.isActive }"
      >
        <div class="card-header">
          <div class="header-left">
            <div class="icon-wrapper">
              <el-icon><Document /></el-icon>
            </div>
            <span class="profile-name" :title="profile.name">{{
              profile.name
            }}</span>
          </div>
          <div class="status-badge" :class="{ 'is-active': profile.isActive }">
            {{ profile.isActive ? 'Running' : 'Stopped' }}
          </div>
        </div>

        <div class="profile-content">
          <div class="info-row">
            <span class="label">Server</span>
            <span class="value server-addr">
              {{ profile.serverAddr || 'Not set' }}:{{
                profile.serverPort || 7000
              }}
            </span>
          </div>

          <div class="info-row">
            <span class="label">Modified</span>
            <span class="value">{{ formatDate(profile.lastModified) }}</span>
          </div>

          <div class="info-row" v-if="profile.isActive">
            <span class="label">Status</span>
            <div class="status-value">
              <span
                class="connection-dot"
                :class="{ connected: profile.connected }"
              ></span>
              {{ profile.connected ? 'Connected' : 'Disconnected' }}
              <span class="proxy-count"
                >({{ profile.activeProxies || 0 }}/{{
                  profile.proxyCount || 0
                }})</span
              >
            </div>
          </div>
        </div>

        <div class="card-actions">
          <el-tooltip content="Start Profile" placement="top">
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

          <el-tooltip content="Stop Profile" placement="top">
            <el-button
              type="warning"
              circle
              :disabled="!profile.isActive"
              @click="deactivateProfile(profile.name)"
              plain
            >
              <el-icon><VideoPause /></el-icon>
            </el-button>
          </el-tooltip>

          <el-tooltip content="Edit Profile" placement="top">
            <el-button
              type="primary"
              circle
              @click="editProfile(profile)"
              plain
            >
              <el-icon><Edit /></el-icon>
            </el-button>
          </el-tooltip>

          <el-tooltip content="Delete Profile" placement="top">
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
      </div>
    </div>

    <!-- Create/Edit Dialog -->
    <el-dialog
      v-model="dialogVisible"
      :title="dialogMode === 'create' ? 'New Profile' : 'Edit Profile'"
      width="60%"
      destroy-on-close
      class="profile-dialog"
    >
      <el-form :model="currentProfile" label-position="top">
        <el-form-item label="Profile Name" v-if="dialogMode === 'create'">
          <el-input
            v-model="currentProfile.name"
            placeholder="e.g. company-server"
          ></el-input>
        </el-form-item>

        <el-form-item label="Configuration (TOML/INI)">
          <div class="editor-toolbar">
            <span class="editor-hint">Supports TOML, INI, JSON, YAML</span>
            <div class="toolbar-actions">
              <el-button size="small" @click="triggerImport" plain>
                <el-icon class="el-icon--left"><Upload /></el-icon> Import File
              </el-button>
              <input
                type="file"
                ref="fileInput"
                style="display: none"
                accept=".toml,.ini,.json,.yaml,.yml"
                @change="handleFileImport"
              />
            </div>
          </div>
          <el-input
            v-model="currentProfile.content"
            type="textarea"
            :rows="15"
            placeholder="Paste your frpc configuration here..."
            class="code-editor"
            spellcheck="false"
          ></el-input>
        </el-form-item>
      </el-form>

      <template #footer>
        <span class="dialog-footer">
          <el-button @click="dialogVisible = false">Cancel</el-button>
          <el-button type="primary" @click="saveProfile"
            >Save Profile</el-button
          >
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
  VideoPause,
  Edit,
  Delete,
  Document,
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

const deactivateProfile = async (name: string) => {
  try {
    const res = await fetch(`/api/profiles/${name}/deactivate`, {
      method: 'POST',
    })
    if (res.ok) {
      ElMessage.success('Profile deactivated')
      fetchProfiles()
    } else {
      const err = await res.text()
      ElMessage.error('Failed to deactivate: ' + err)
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
  /* No default background/padding needed as it's handled by app shell */
}

.header-actions {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 32px;
}

.title-section h2 {
  margin: 0;
  font-size: 28px;
  color: var(--el-text-color-primary);
  font-weight: 700;
}

.subtitle {
  color: var(--el-text-color-secondary);
  font-size: 14px;
  margin-top: 4px;
  display: block;
}

.create-btn {
  font-weight: 600;
  border-radius: 8px;
}

.profiles-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
  gap: 24px;
}

.profile-card {
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-lighter);
  border-radius: 16px;
  padding: 24px;
  display: flex;
  flex-direction: column;
  transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  position: relative;
  overflow: hidden;
}

.profile-card:hover {
  transform: translateY(-4px);
  box-shadow: 0 12px 24px -10px rgba(0, 0, 0, 0.1);
  border-color: var(--el-color-primary-light-5);
}

.active-profile {
  border-color: var(--el-color-success-light-5);
  background: linear-gradient(
    to bottom right,
    var(--el-bg-color),
    var(--el-color-success-light-9)
  );
}

.active-profile:hover {
  box-shadow: 0 12px 24px -10px rgba(103, 194, 58, 0.15);
}

.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20px;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 12px;
}

.icon-wrapper {
  width: 40px;
  height: 40px;
  border-radius: 10px;
  background: var(--el-fill-color-light);
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--el-text-color-secondary);
  font-size: 20px;
}

.active-profile .icon-wrapper {
  background: var(--el-color-success-light-8);
  color: var(--el-color-success);
}

.profile-name {
  font-weight: 600;
  font-size: 16px;
  color: var(--el-text-color-primary);
  max-width: 150px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.status-badge {
  font-size: 12px;
  padding: 4px 10px;
  border-radius: 20px;
  background: var(--el-fill-color);
  color: var(--el-text-color-secondary);
  font-weight: 600;
}

.status-badge.is-active {
  background: var(--el-color-success-light-9);
  color: var(--el-color-success);
}

.profile-content {
  flex: 1;
  display: flex;
  flex-direction: column;
  gap: 12px;
  margin-bottom: 20px;
}

.info-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-size: 13px;
}

.label {
  color: var(--el-text-color-secondary);
}

.value {
  color: var(--el-text-color-primary);
  font-weight: 500;
}

.server-addr {
  font-family: var(--font-mono);
  background: var(--el-fill-color-light);
  padding: 2px 6px;
  border-radius: 4px;
}

.status-value {
  display: flex;
  align-items: center;
  gap: 6px;
}

.connection-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
  background: var(--el-color-danger);
}

.connection-dot.connected {
  background: var(--el-color-success);
  box-shadow: 0 0 0 2px var(--el-color-success-light-8);
}

.proxy-count {
  color: var(--el-text-color-secondary);
  font-size: 12px;
}

.card-actions {
  padding-top: 16px;
  border-top: 1px solid var(--el-border-color-lighter);
  display: flex;
  justify-content: flex-end;
  gap: 8px;
}

/* Editor Dialog */
.editor-toolbar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 8px;
}

.editor-hint {
  font-size: 12px;
  color: var(--el-text-color-secondary);
}

.code-editor :deep(.el-textarea__inner) {
  font-family: var(--font-mono);
  background-color: var(--el-fill-color-dark);
  color: var(--el-text-color-primary);
  line-height: 1.6;
  font-size: 13px;
}
</style>
