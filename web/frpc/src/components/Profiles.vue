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
        class="profile-card glass-card border-gradient"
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
                <span class="server-tag glass-card">
                  <el-icon><Connection /></el-icon>
                  <span class="server-text"
                    >{{ profile.serverAddr }}:{{ profile.serverPort }}</span
                  >
                </span>
              </div>
            </div>
            <div
              class="status-indicator glass-card"
              :class="{ active: profile.isActive }"
            >
              {{ profile.isActive ? 'Active' : 'Idle' }}
            </div>
          </div>

          <div class="card-stats glass-card" v-if="profile.isActive">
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
          <div class="card-stats empty-stats glass-card" v-else>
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
    const [profilesRes, activeRes] = await Promise.all([
      fetch('/api/profiles'),
      fetch('/api/profiles/active'),
    ])
    if (!profilesRes.ok) {
      return
    }
    const profilesData: Profile[] = await profilesRes.json()
    let activeNames: Set<string> | null = null
    if (activeRes.ok) {
      const activeData: { name?: string }[] = await activeRes.json()
      activeNames = new Set(
        activeData
          .map((item) => item.name)
          .filter((name): name is string => Boolean(name)),
      )
    }
    profiles.value = profilesData.map((profile) => ({
      ...profile,
      isActive: activeNames ? activeNames.has(profile.name) : profile.isActive,
    }))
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
  gap: 32px;
}

.actions-bar {
  display: flex;
  justify-content: flex-end;
}

.create-btn {
  border-radius: 16px;
  font-weight: 700;
  padding: 14px 32px;
  background: var(--gradient-primary);
  border: none;
  color: white;
  box-shadow: 0 8px 24px rgba(102, 126, 234, 0.4);
  transition: all 0.3s var(--ease-spring);
}

.create-btn:hover {
  transform: translateY(-3px);
  box-shadow: 0 12px 32px rgba(102, 126, 234, 0.5);
}

.profiles-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(380px, 1fr));
  gap: 28px;
}

.profile-card {
  position: relative;
  border-radius: 24px;
  padding: 6px;
  transition: all 0.4s var(--ease-spring);
  overflow: hidden;
}

.profile-card:hover {
  transform: translateY(-6px) scale(1.01);
  box-shadow: 0 24px 48px rgba(0, 0, 0, 0.15);
}

.profile-card.is-active:hover {
  box-shadow: 0 24px 48px rgba(102, 126, 234, 0.3);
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

.is-active .card-glow {
  background: var(--gradient-primary);
  box-shadow: 0 0 24px rgba(102, 126, 234, 0.5);
}

.card-content {
  padding: 28px;
  display: flex;
  flex-direction: column;
  height: 100%;
  box-sizing: border-box;
}

.card-top {
  display: grid;
  grid-template-columns: 52px minmax(0, 1fr) auto;
  align-items: flex-start;
  column-gap: 18px;
  row-gap: 10px;
  margin-bottom: 28px;
}

.profile-icon {
  width: 52px;
  height: 52px;
  border-radius: 16px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 24px;
  background: rgba(255, 255, 255, 0.3);
  backdrop-filter: blur(10px);
  border: 1px solid rgba(255, 255, 255, 0.5);
  color: var(--app-text-color);
  transition: all 0.3s var(--ease-smooth);
}

html.dark .profile-icon {
  background: rgba(30, 41, 59, 0.5);
  border-color: rgba(255, 255, 255, 0.1);
}

.is-active .profile-icon {
  background: rgba(102, 126, 234, 0.2);
  border-color: rgba(102, 126, 234, 0.4);
  color: var(--el-color-primary);
  box-shadow: 0 4px 16px rgba(102, 126, 234, 0.3);
}

.profile-header {
  flex: 1;
  min-width: 0;
}

.profile-name {
  margin: 0 0 6px 0;
  font-size: 20px;
  font-weight: 800;
  color: var(--app-text-color);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.profile-meta {
  display: flex;
  gap: 14px;
  min-width: 0;
  flex-wrap: wrap;
}

.server-tag {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  color: var(--app-text-muted);
  font-family: var(--font-mono);
  padding: 4px 10px;
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.03);
  min-width: 0;
  max-width: 100%;
}

html.dark .server-tag {
  background: rgba(255, 255, 255, 0.03);
}

.server-tag .el-icon {
  flex-shrink: 0;
}
.server-tag .server-text {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.status-indicator {
  font-size: 12px;
  font-weight: 800;
  padding: 6px 14px;
  border-radius: 10px;
  background: rgba(0, 0, 0, 0.05);
  color: var(--app-text-muted);
  text-transform: uppercase;
  letter-spacing: 0.05em;
  transition: all 0.3s var(--ease-smooth);
  flex-shrink: 0;
}

html.dark .status-indicator {
  background: rgba(255, 255, 255, 0.05);
}

.status-indicator.active {
  background: rgba(16, 185, 129, 0.15);
  color: var(--el-color-success);
  box-shadow: 0 2px 8px rgba(16, 185, 129, 0.3);
}

.card-stats {
  display: flex;
  justify-content: space-around;
  align-items: center;
  padding: 20px;
  border-radius: 16px;
  margin-bottom: 28px;
  background: rgba(255, 255, 255, 0.3);
  backdrop-filter: blur(10px);
  border: 1px solid rgba(255, 255, 255, 0.5);
}

html.dark .card-stats {
  background: rgba(30, 41, 59, 0.4);
  border-color: rgba(255, 255, 255, 0.1);
}

.empty-stats {
  justify-content: center;
  color: var(--app-text-muted);
  font-size: 13px;
  font-style: italic;
  padding: 24px;
}

.stat-item {
  text-align: center;
}

.stat-val {
  font-size: 20px;
  font-weight: 800;
  color: var(--app-text-color);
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
  letter-spacing: 0.08em;
  font-weight: 700;
  margin-top: 4px;
}

.stat-divider {
  width: 1px;
  height: 28px;
  background: rgba(0, 0, 0, 0.08);
}

html.dark .stat-divider {
  background: rgba(255, 255, 255, 0.1);
}

.card-actions {
  display: flex;
  justify-content: space-between;
  margin-top: auto;
  align-items: center;
}

.action-group {
  display: flex;
  gap: 10px;
}

.icon-btn {
  width: 44px;
  height: 44px;
  border-radius: 12px;
  border: none;
  background: rgba(255, 255, 255, 0.3);
  backdrop-filter: blur(10px);
  color: var(--app-text-color);
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 18px;
  transition: all 0.3s var(--ease-spring);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.08);
}

html.dark .icon-btn {
  background: rgba(30, 41, 59, 0.5);
}

.icon-btn:hover {
  transform: translateY(-3px) scale(1.05);
  box-shadow: 0 8px 20px rgba(0, 0, 0, 0.15);
}

.icon-btn.success {
  background: rgba(16, 185, 129, 0.2);
  color: var(--el-color-success);
}
.icon-btn.success:hover {
  background: var(--el-color-success);
  color: white;
  box-shadow: 0 8px 24px rgba(16, 185, 129, 0.4);
}

.icon-btn.warning {
  background: rgba(245, 158, 11, 0.2);
  color: var(--el-color-warning);
}
.icon-btn.warning:hover {
  background: var(--el-color-warning);
  color: white;
  box-shadow: 0 8px 24px rgba(245, 158, 11, 0.4);
}

.icon-btn.danger:hover {
  background: var(--el-color-danger);
  color: white;
}

.icon-btn:disabled {
  opacity: 0.4;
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
  border-radius: 16px;
  overflow: hidden;
  background: rgba(0, 0, 0, 0.2);
  backdrop-filter: blur(10px);
  border: 1px solid rgba(255, 255, 255, 0.2);
}

.custom-dialog :deep(.el-dialog__body) {
  padding-top: 10px;
}
</style>
