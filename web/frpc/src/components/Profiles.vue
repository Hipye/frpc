<template>
  <div class="profiles-container">
    <div class="actions-bar">
      <el-button
        type="primary"
        size="large"
        class="create-btn"
        @click="showCreateDialog"
      >
        <el-icon class="el-icon--left"><Plus /></el-icon> New Profile
      </el-button>
    </div>

    <div v-if="profiles.length === 0" class="empty-state">
      <el-empty description="No profiles found. Create one to get started." />
    </div>

    <div class="profiles-grid" v-else>
      <div
        v-for="profile in profiles"
        :key="profile.name"
        class="profile-card"
        :class="{ 'is-active': profile.isActive }"
      >
        <div class="card-glow"></div>

        <div class="card-content">
          <div class="card-top">
            <div class="profile-icon">
              <el-icon><Monitor /></el-icon>
            </div>
            <div class="profile-header">
              <h3 class="profile-name">{{ profile.name }}</h3>
              <div class="profile-meta">
                <span class="server-tag">
                  <el-icon><Connection /></el-icon>
                  {{ profile.serverAddr }}:{{ profile.serverPort }}
                </span>
              </div>
            </div>
            <div class="status-indicator" :class="{ active: profile.isActive }">
              {{ profile.isActive ? 'Active' : 'Idle' }}
            </div>
          </div>

          <div class="card-stats" v-if="profile.isActive">
            <div class="stat-item">
              <div class="stat-val">{{ profile.activeProxies || 0 }}</div>
              <div class="stat-lbl">Running</div>
            </div>
            <div class="stat-divider"></div>
            <div class="stat-item">
              <div class="stat-val">{{ profile.proxyCount || 0 }}</div>
              <div class="stat-lbl">Total</div>
            </div>
            <div class="stat-divider"></div>
            <div class="stat-item">
              <div
                class="stat-val status-color"
                :class="{ connected: profile.connected }"
              >
                {{ profile.connected ? 'OK' : 'ERR' }}
              </div>
              <div class="stat-lbl">Health</div>
            </div>
          </div>
          <div class="card-stats empty-stats" v-else>
            <span class="inactive-text">Server configuration idle</span>
          </div>

          <div class="card-actions">
            <div class="action-group main">
              <el-tooltip
                content="Start Service"
                placement="top"
                v-if="!profile.isActive"
              >
                <button
                  class="icon-btn success"
                  @click="activateProfile(profile.name)"
                >
                  <el-icon><VideoPlay /></el-icon>
                </button>
              </el-tooltip>
              <el-tooltip content="Stop Service" placement="top" v-else>
                <button
                  class="icon-btn warning"
                  @click="deactivateProfile(profile.name)"
                >
                  <el-icon><VideoPause /></el-icon>
                </button>
              </el-tooltip>
            </div>

            <div class="action-group secondary">
              <el-tooltip content="Edit Configuration" placement="top">
                <button class="icon-btn" @click="editProfile(profile)">
                  <el-icon><EditPen /></el-icon>
                </button>
              </el-tooltip>
              <el-tooltip content="Delete Profile" placement="top">
                <button
                  class="icon-btn danger"
                  :disabled="profile.isActive"
                  @click="deleteProfile(profile.name)"
                >
                  <el-icon><Delete /></el-icon>
                </button>
              </el-tooltip>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Dialog -->
    <el-dialog
      v-model="dialogVisible"
      :title="dialogMode === 'create' ? 'New Profile' : 'Edit Profile'"
      width="800px"
      destroy-on-close
      class="custom-dialog"
      :close-on-click-modal="false"
    >
      <el-form
        :model="currentProfile"
        label-position="top"
        class="profile-form"
      >
        <el-form-item label="Profile Name" v-if="dialogMode === 'create'">
          <el-input
            v-model="currentProfile.name"
            placeholder="e.g. production-server"
            size="large"
          />
        </el-form-item>

        <el-form-item class="editor-item">
          <template #label>
            <div class="editor-label">
              <span>Configuration</span>
              <div class="editor-actions">
                <el-button size="small" @click="triggerImport" text bg>
                  <el-icon class="el-icon--left"><Upload /></el-icon> Import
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
          </template>

          <div class="editor-container">
            <codemirror
              v-model="currentProfile.content"
              placeholder="Paste your frpc configuration here..."
              :style="{ height: '400px' }"
              :autofocus="true"
              :indent-with-tab="true"
              :tab-size="2"
              :extensions="extensions"
            />
          </div>
        </el-form-item>
      </el-form>

      <template #footer>
        <div class="dialog-footer">
          <el-button @click="dialogVisible = false" size="large"
            >Cancel</el-button
          >
          <el-button type="primary" @click="saveProfile" size="large">
            {{ dialogMode === 'create' ? 'Create Profile' : 'Save Changes' }}
          </el-button>
        </div>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
defineOptions({ name: 'ProfilesView' })

import { ref, onActivated } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import {
  Plus,
  VideoPlay,
  VideoPause,
  EditPen,
  Delete,
  Monitor,
  Connection,
  Upload,
} from '@element-plus/icons-vue'
import Codemirror from 'codemirror-editor-vue3'
import { oneDark } from '@codemirror/theme-one-dark'
import { StreamLanguage } from '@codemirror/language'
import { toml } from '@codemirror/legacy-modes/mode/toml'
import { yaml } from '@codemirror/legacy-modes/mode/yaml'
import { properties } from '@codemirror/legacy-modes/mode/properties'
import { json } from '@codemirror/legacy-modes/mode/javascript'

const extensions = [
  oneDark,
  StreamLanguage.define(toml),
  StreamLanguage.define(yaml),
  StreamLanguage.define(properties),
  StreamLanguage.define(json),
]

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

    const res = await fetch(url, { method, headers, body })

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
    'Delete Profile',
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

onActivated(() => {
  fetchProfiles()
})
</script>

<style scoped>
.profiles-container {
  display: flex;
  flex-direction: column;
  gap: 24px;
}

.actions-bar {
  display: flex;
  justify-content: flex-end;
}

.create-btn {
  border-radius: 12px;
  font-weight: 600;
  box-shadow: 0 4px 12px rgba(99, 102, 241, 0.3);
}

.profiles-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(360px, 1fr));
  gap: 24px;
}

.profile-card {
  position: relative;
  background: var(--el-bg-color);
  border-radius: 20px;
  border: 1px solid var(--el-border-color-lighter);
  transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
  overflow: hidden;
}

.profile-card:hover {
  transform: translateY(-4px);
  box-shadow: 0 16px 32px -12px rgba(0, 0, 0, 0.1);
}

.profile-card.is-active {
  border-color: var(--el-color-primary-light-5);
}

.card-glow {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  height: 4px;
  background: transparent;
  transition: background 0.3s ease;
}

.is-active .card-glow {
  background: var(--gradient-primary);
}

.card-content {
  padding: 24px;
  display: flex;
  flex-direction: column;
  height: 100%;
  box-sizing: border-box;
}

.card-top {
  display: flex;
  align-items: flex-start;
  gap: 16px;
  margin-bottom: 24px;
}

.profile-icon {
  width: 48px;
  height: 48px;
  border-radius: 14px;
  background: var(--el-fill-color-light);
  color: var(--el-text-color-secondary);
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 24px;
}

.is-active .profile-icon {
  background: var(--el-color-primary-light-9);
  color: var(--el-color-primary);
}

.profile-header {
  flex: 1;
}

.profile-name {
  margin: 0 0 4px 0;
  font-size: 18px;
  font-weight: 700;
  color: var(--el-text-color-primary);
}

.profile-meta {
  display: flex;
  gap: 12px;
}

.server-tag {
  display: flex;
  align-items: center;
  gap: 4px;
  font-size: 13px;
  color: var(--app-text-muted);
  font-family: var(--font-mono);
}

.status-indicator {
  font-size: 12px;
  font-weight: 600;
  padding: 4px 10px;
  border-radius: 20px;
  background: var(--el-fill-color);
  color: var(--el-text-color-disabled);
}

.status-indicator.active {
  background: var(--el-color-success-light-9);
  color: var(--el-color-success);
}

.card-stats {
  display: flex;
  justify-content: space-around;
  align-items: center;
  background: var(--el-fill-color-lighter);
  padding: 16px;
  border-radius: 12px;
  margin-bottom: 24px;
}

.empty-stats {
  justify-content: center;
  color: var(--el-text-color-placeholder);
  font-size: 13px;
  font-style: italic;
}

.stat-item {
  text-align: center;
}

.stat-val {
  font-size: 18px;
  font-weight: 700;
  color: var(--el-text-color-primary);
  line-height: 1.2;
}

.stat-val.status-color {
  color: var(--el-color-danger);
}
.stat-val.status-color.connected {
  color: var(--el-color-success);
}

.stat-lbl {
  font-size: 11px;
  color: var(--app-text-muted);
  text-transform: uppercase;
  margin-top: 4px;
}

.stat-divider {
  width: 1px;
  height: 24px;
  background: var(--el-border-color-lighter);
}

.card-actions {
  display: flex;
  justify-content: space-between;
  margin-top: auto;
  align-items: center;
}

.action-group {
  display: flex;
  gap: 8px;
}

.icon-btn {
  width: 40px;
  height: 40px;
  border-radius: 10px;
  border: none;
  background: var(--el-fill-color);
  color: var(--el-text-color-secondary);
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 18px;
  transition: all 0.2s;
}

.icon-btn:hover {
  background: var(--el-fill-color-dark);
  color: var(--el-text-color-primary);
  transform: translateY(-2px);
}

.icon-btn.success {
  background: var(--el-color-success-light-9);
  color: var(--el-color-success);
}
.icon-btn.success:hover {
  background: var(--el-color-success);
  color: white;
}

.icon-btn.warning {
  background: var(--el-color-warning-light-9);
  color: var(--el-color-warning);
}
.icon-btn.warning:hover {
  background: var(--el-color-warning);
  color: white;
}

.icon-btn.danger:hover {
  background: var(--el-color-danger);
  color: white;
}

.icon-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
  transform: none;
}

/* Dialog Styles */
.editor-label {
  display: flex;
  justify-content: space-between;
  align-items: center;
  width: 100%;
}

.editor-container {
  border: 1px solid var(--el-border-color);
  border-radius: 8px;
  overflow: hidden;
}

.custom-dialog :deep(.el-dialog__body) {
  padding-top: 10px;
}
</style>
