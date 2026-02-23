<template>
  <div class="profiles-container">
    <div class="actions-bar animate-slide-in-up">
      <button @click="showCreateDialog" class="create-btn cursor-pointer">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" width="20" height="20">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 4v16m8-8H4" />
        </svg>
        New Profile
      </button>
    </div>

    <div v-if="profiles.length === 0" class="empty-state stagger-item">
      <div class="empty-icon">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" width="64" height="64">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="1.5" d="M9 13h6m-3-3v6m-9 1V7a2 2 0 012-2h6l2 2h6a2 2 0 012 2v8a2 2 0 01-2 2H5a2 2 0 01-2-2V5a2 2 0 012-2h6l2 2h6a2 2 0 012 2v8a2 2 0 01-2 2H5a2 2 0 01-2-2z" />
        </svg>
      </div>
      <p class="empty-text">No profiles found. Create one to get started.</p>
    </div>

    <div class="profiles-grid" v-else>
      <div
        v-for="(profile, index) in profiles"
        :key="profile.name"
        class="profile-card stagger-item"
        :class="{ 'is-active': profile.isActive }"
        :style="{ animationDelay: `${Math.min(index * 0.1, 0.8)}s` }"
      >
        <div class="card-content">
          <div class="card-top">
            <div class="profile-icon">
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor">
                <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z" />
              </svg>
            </div>
            <div class="profile-header">
              <h3 class="profile-name">{{ profile.name }}</h3>
              <div class="profile-meta">
                <span class="server-tag">
                  <svg viewBox="0 0 24 24" fill="none" stroke="currentColor">
                    <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M13.828 10.172a4 4 0 00-5.656 0l-4 4a4 4 0 105.656 5.656l1.102-1.101m-.758-4.899a4 4 0 005.656 0l4-4a4 4 0 00-5.656-5.656l-1.1 1.1" />
                  </svg>
                  <span class="server-text">{{ profile.serverAddr }}:{{ profile.serverPort }}</span>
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
              <div class="stat-val status-color" :class="{ connected: profile.connected }">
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
              <button
                v-if="!profile.isActive"
                class="icon-btn success cursor-pointer"
                @click="activateProfile(profile.name)"
                title="Start Service"
              >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M14.752 11.168l-3.197-2.132A1 1 0 0010 9.87v4.263a1 1 0 001.555.832l3.197-2.132a1 1 0 000-1.664z" />
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
                </svg>
              </button>
              <button
                v-else
                class="icon-btn warning cursor-pointer"
                @click="deactivateProfile(profile.name)"
                title="Stop Service"
              >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10 9v6m4-6v6m7-3a9 9 0 11-18 0 9 9 0 0118 0z" />
                </svg>
              </button>
            </div>

            <div class="action-group secondary">
              <button class="icon-btn cursor-pointer" @click="editProfile(profile)" title="Edit Configuration">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" />
                </svg>
              </button>
              <button
                class="icon-btn danger cursor-pointer"
                :disabled="profile.isActive"
                @click="deleteProfile(profile.name)"
                title="Delete Profile"
              >
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                </svg>
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Dialog -->
    <div v-if="dialogVisible" class="dialog-overlay" @click.self="dialogVisible = false">
      <div class="dialog-box">
        <div class="dialog-header">
          <h2 class="dialog-title">{{ dialogMode === 'create' ? 'New Profile' : 'Edit Profile' }}</h2>
          <button class="close-btn cursor-pointer" @click="dialogVisible = false">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" width="20" height="20">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M6 18L18 6M6 6l12 12" />
            </svg>
          </button>
        </div>

        <div class="dialog-body">
          <div class="form-group" v-if="dialogMode === 'create'">
            <label class="form-label">Profile Name</label>
            <input
              v-model="currentProfile.name"
              type="text"
              placeholder="e.g. production-server"
              class="form-input"
            />
          </div>

          <div class="form-group editor-group">
            <div class="editor-label">
              <span class="label-text">Configuration</span>
              <button class="import-btn cursor-pointer" @click="triggerImport">
                <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" width="16" height="16">
                  <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" />
                </svg>
                Import
              </button>
              <input
                type="file"
                ref="fileInput"
                style="display: none"
                accept=".toml,.ini,.json,.yaml,.yml"
                @change="handleFileImport"
              />
            </div>

            <div class="editor-container">
              <codemirror
                ref="editorRef"
                v-model="currentProfile.content"
                :key="editorKey"
                placeholder="Paste your frpc configuration here..."
                :style="{ height: '400px' }"
                :autofocus="true"
                :indent-with-tab="true"
                :tab-size="2"
                :extensions="extensions"
                @ready="handleEditorReady"
              />
            </div>
          </div>
        </div>

        <div class="dialog-footer">
          <button class="btn btn-secondary cursor-pointer" @click="dialogVisible = false">
            Cancel
          </button>
          <button class="btn btn-primary cursor-pointer" @click="saveProfile">
            {{ dialogMode === 'create' ? 'Create Profile' : 'Save Changes' }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
defineOptions({ name: 'ProfilesView' })

import { ref, onMounted, onActivated, nextTick, watch } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import Codemirror from 'codemirror-editor-vue3'
import { oneDark } from '@codemirror/theme-one-dark'
import { StreamLanguage } from '@codemirror/language'
import { EditorView } from '@codemirror/view'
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
const editorKey = ref(0)  // Force editor re-render when needed
const editorRef = ref<any>(null)  // Reference to Codemirror component
const editorView = ref<EditorView | null>(null)  // Reference to EditorView instance

// Handle editor ready event
const handleEditorReady = (payload: any) => {
  console.log('[Profiles] Editor ready:', payload)
  editorView.value = payload.view
  // When editor is ready, set content if currentProfile has content
  if (currentProfile.value.content && payload.view) {
    const content = currentProfile.value.content
    const editor = payload.view as EditorView
    // Get current content
    const currentContent = editor.state.doc.toString()
    if (currentContent !== content) {
      console.log('[Profiles] Setting content from handleEditorReady, length:', content.length)
      // Update editor content directly
      editor.dispatch({
        changes: {
          from: 0,
          to: currentContent.length,
          insert: content,
        },
      })
    }
  }
}

// Watch for content changes to ensure Codemirror updates
watch(() => currentProfile.value.content, (newContent, oldContent) => {
  console.log('[Profiles] currentProfile.content changed:', {
    oldLength: oldContent?.length || 0,
    newLength: newContent?.length || 0,
    dialogVisible: dialogVisible.value,
    dialogMode: dialogMode.value
  })
})

// Also watch dialog visibility
watch(() => dialogVisible.value, (newVal) => {
  console.log('[Profiles] Dialog visibility changed:', newVal)
  if (newVal) {
    console.log('[Profiles] Content in editor when dialog opens:', {
      name: currentProfile.value.name,
      contentLength: currentProfile.value.content?.length || 0,
      contentPreview: currentProfile.value.content?.substring(0, 50) || ''
    })

    // Manually set content after a delay to ensure editor is ready
    nextTick(() => {
      if (editorView.value && currentProfile.value.content) {
        const content = currentProfile.value.content
        const editor = editorView.value
        const currentContent = editor.state.doc.toString()

        console.log('[Profiles] Updating editor content after dialog open:', {
          currentLength: currentContent.length,
          targetLength: content.length,
          contentMatch: currentContent === content
        })

        if (currentContent !== content) {
          editor.dispatch({
            changes: {
              from: 0,
              to: currentContent.length,
              insert: content,
            },
          })
          console.log('[Profiles] Content manually set, length:', content.length)
        }
      }
    })
  }
})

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
    ElMessage.error({
      message: 'Failed to fetch profiles',
      offset: 80,
    })
  }
}

const showCreateDialog = async () => {
  dialogMode.value = 'create'
  const defaultContent = `# frpc.toml
serverAddr = "127.0.0.1"
serverPort = 7000

[[proxies]]
name = "test-tcp"
type = "tcp"
localIP = "127.0.0.1"
localPort = 22
remotePort = 6000
`
  // Increment editor key to force fresh editor instance
  editorKey.value += 1
  // Set properties
  currentProfile.value.name = ''
  currentProfile.value.content = defaultContent
  dialogVisible.value = true
}

const editProfile = async (profile: Profile) => {
  console.log('[Profiles] Edit profile:', profile.name)
  try {
    const res = await fetch(`/api/profiles/${profile.name}`)
    console.log('[Profiles] Response status:', res.status)
    if (res.ok) {
      // First, hide any existing dialog
      dialogVisible.value = false

      // Wait for DOM to be cleaned up
      await nextTick()

      // Fetch content and set everything together
      const content = await res.text()
      console.log('[Profiles] Content length:', content.length)
      console.log('[Profiles] Content preview (first 100 chars):', content.substring(0, 100))

      // Increment editor key to force re-creation
      editorKey.value += 1

      // Set all data at once
      dialogMode.value = 'edit'
      currentProfile.value = {
        name: profile.name,
        content: content
      }

      console.log('[Profiles] currentProfile.value after setting:', {
        name: currentProfile.value.name,
        contentLength: currentProfile.value.content?.length,
        contentPreview: currentProfile.value.content?.substring(0, 50),
        editorKey: editorKey.value
      })

      // Wait for reactivity and show dialog
      await nextTick()
      dialogVisible.value = true

      console.log('[Profiles] Dialog visible with content loaded')
    } else {
      const errorText = await res.text()
      console.error('[Profiles] Failed to load profile:', errorText)
      ElMessage.error({
        message: `Failed to load profile: ${errorText}`,
        offset: 80,
      })
    }
  } catch (error) {
    console.error('[Profiles] Network error:', error)
    ElMessage.error({
      message: 'Network error',
      offset: 80,
    })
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
        const content = e.target.result as string
        if (dialogMode.value === 'create' && !currentProfile.value.name) {
          const name = file.name.split('.')[0]
          currentProfile.value.name = ensureUniqueName(name)
        }
        currentProfile.value.content = content
      }
    }
    reader.readAsText(file)
    target.value = ''
  }
}

const saveProfile = async () => {
  if (!currentProfile.value.name || !currentProfile.value.content) {
    ElMessage.warning({
      message: 'Name and content are required',
      offset: 80,
    })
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
      ElMessage.success({
        message: 'Profile saved successfully',
        offset: 80,
      })
      dialogVisible.value = false
      fetchProfiles()
    } else {
      const err = await res.text()
      ElMessage.error({
        message: 'Failed to save: ' + err,
        offset: 80,
      })
    }
  } catch (error) {
    ElMessage.error({
      message: 'Network error',
      offset: 80,
    })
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
        ElMessage.success({
          message: 'Profile deleted',
          offset: 80,
        })
        fetchProfiles()
      } else {
        const err = await res.text()
        ElMessage.error({
          message: 'Failed to delete: ' + err,
          offset: 80,
        })
      }
    } catch (error) {
      ElMessage.error({
        message: 'Network error',
        offset: 80,
      })
    }
  })
}

const activateProfile = async (name: string) => {
  try {
    const res = await fetch(`/api/profiles/${name}/activate`, {
      method: 'POST',
    })
    if (res.ok) {
      ElMessage.success({
        message: 'Profile activated',
        offset: 80,
      })
      fetchProfiles()
    } else {
      const err = await res.text()
      ElMessage.error({
        message: 'Failed to activate: ' + err,
        offset: 80,
      })
    }
  } catch (error) {
    ElMessage.error({
      message: 'Network error',
      offset: 80,
    })
  }
}

const deactivateProfile = async (name: string) => {
  try {
    const res = await fetch(`/api/profiles/${name}/deactivate`, {
      method: 'POST',
    })
    if (res.ok) {
      ElMessage.success({
        message: 'Profile deactivated',
        offset: 80,
      })
      fetchProfiles()
    } else {
      const err = await res.text()
      ElMessage.error({
        message: 'Failed to deactivate: ' + err,
        offset: 80,
      })
    }
  } catch (error) {
    ElMessage.error({
      message: 'Network error',
      offset: 80,
    })
  }
}

onMounted(() => {
  fetchProfiles()
})

onActivated(() => {
  fetchProfiles()
})
</script>

<style scoped>
.profiles-container {
  display: flex;
  flex-direction: column;
  gap: 32px;
  padding: 40px 24px;
  max-width: 1400px;
  margin: 0 auto;
  width: 100%;
  box-sizing: border-box;
}

.actions-bar {
  display: flex;
  justify-content: flex-end;
}

.create-btn {
  display: flex;
  align-items: center;
  gap: 8px;
  background: var(--neon-green);
  color: #0d0d0d;
  border: none;
  padding: 12px 24px;
  border-radius: 8px;
  font-size: 14px;
  font-weight: 700;
  cursor: pointer;
  transition: all 0.3s var(--ease-smooth);
}

.create-btn:hover {
  box-shadow: 0 0 20px var(--neon-green-glow);
  transform: scale(1.05);
}

.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 80px 20px;
}

.empty-icon {
  color: var(--app-text-muted);
  margin-bottom: 24px;
}

.empty-text {
  color: var(--app-text-muted);
  font-size: 16px;
}

.profiles-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(360px, 1fr));
  gap: 24px;
}

.profile-card {
  position: relative;
  background: var(--card-bg);
  border: 1px solid var(--card-border);
  border-radius: 12px;
  padding: 4px;
  transition: all 0.3s var(--ease-smooth);
  overflow: visible;
}

.profile-card:hover {
  border-color: var(--neon-green);
  box-shadow: 0 12px 32px var(--neon-green-glow);
}

.profile-card.is-active:hover {
  border-color: #22c55e;
  box-shadow: 0 12px 32px rgba(34, 197, 94, 0.3);
}

.card-content {
  padding: 16px;
  display: flex;
  flex-direction: column;
  height: 100%;
  gap: 12px;
  box-sizing: border-box;
}

.card-top {
  display: flex;
  align-items: center;
  gap: 10px;
  padding-bottom: 4px;
}

.profile-icon {
  flex-shrink: 0;
  width: 32px;
  height: 32px;
  border-radius: 6px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(0, 0, 0, 0.3);
  border: 1px solid var(--card-border);
  color: var(--app-text-color);
  transition: all 0.3s var(--ease-smooth);
}

.profile-icon svg {
  width: 16px;
  height: 16px;
  display: block;
}

.profile-card.is-active .profile-icon {
  background: rgba(34, 197, 94, 0.15);
  border-color: #22c55e;
  color: #22c55e;
  box-shadow: 0 0 16px rgba(34, 197, 94, 0.3);
}

.profile-header {
  flex: 1;
  min-width: 0;
  overflow: hidden;
}

.profile-name {
  margin: 0 0 6px 0;
  font-size: 15px;
  font-weight: 700;
  color: var(--app-text-color);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.profile-meta {
  display: flex;
  gap: 12px;
  min-width: 0;
  flex-wrap: wrap;
}

.server-tag {
  display: flex;
  align-items: center;
  gap: 5px;
  font-size: 11px;
  color: var(--app-text-muted);
  font-family: var(--font-mono);
  padding: 3px 8px;
  border-radius: 5px;
  background: rgba(0, 0, 0, 0.2);
  border: 1px solid var(--card-border);
  min-width: 0;
}

.server-tag svg {
  flex-shrink: 0;
  width: 12px;
  height: 12px;
}

.server-text {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.status-indicator {
  flex-shrink: 0;
  font-size: 9px;
  font-weight: 700;
  padding: 3px 8px;
  border-radius: 4px;
  background: rgba(0, 0, 0, 0.3);
  border: 1px solid var(--card-border);
  color: var(--app-text-muted);
  text-transform: uppercase;
  letter-spacing: 0.05em;
  transition: all 0.3s var(--ease-smooth);
}

.status-indicator.active {
  background: rgba(34, 197, 94, 0.15);
  border-color: #22c55e;
  color: #22c55e;
  box-shadow: 0 0 16px rgba(34, 197, 94, 0.3);
}

.card-stats {
  display: flex;
  justify-content: space-around;
  align-items: center;
  padding: 16px;
  border-radius: 10px;
  background: rgba(0, 0, 0, 0.3);
  border: 1px solid var(--card-border);
}

.empty-stats {
  justify-content: center;
}

.inactive-text {
  color: var(--app-text-muted);
  font-size: 13px;
  font-style: italic;
}

.stat-item {
  text-align: center;
}

.stat-val {
  font-size: 20px;
  font-weight: 700;
  color: var(--app-text-color);
  line-height: 1.2;
}

.stat-val.status-color {
  color: #ef4444;
}

.stat-val.status-color.connected {
  color: #22c55e;
}

.stat-lbl {
  font-size: 11px;
  color: var(--app-text-muted);
  text-transform: uppercase;
  letter-spacing: 0.1em;
  font-weight: 700;
  margin-top: 4px;
}

.stat-divider {
  width: 1px;
  height: 24px;
  background: var(--card-border);
}

.card-actions {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-top: auto;
}

.action-group {
  display: flex;
  align-items: center;
  gap: 6px;
}

.action-group.main {
  flex-shrink: 0;
}

.action-group.secondary {
  opacity: 0.8;
}

.profile-card:hover .action-group.secondary {
  opacity: 1;
}

.icon-btn {
  flex-shrink: 0;
  width: 32px;
  height: 32px;
  border-radius: 6px;
  border: 1px solid var(--card-border);
  background: rgba(0, 0, 0, 0.3);
  color: var(--app-text-color);
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 14px;
  transition: all 0.3s var(--ease-smooth);
  padding: 0;
  box-sizing: border-box;
}

.icon-btn svg {
  width: 16px;
  height: 16px;
  display: block;
}

.icon-btn:hover:not(:disabled) {
  border-color: var(--neon-green);
  background: var(--neon-green-dim);
  transform: scale(1.05);
}

.icon-btn.success {
  border-color: #22c55e;
  background: rgba(34, 197, 94, 0.1);
  color: #22c55e;
}

.icon-btn.success:hover:not(:disabled) {
  background: #22c55e;
  color: #0d0d0d;
  box-shadow: 0 0 16px rgba(34, 197, 94, 0.4);
}

.icon-btn.warning {
  border-color: #f59e0b;
  background: rgba(245, 158, 11, 0.1);
  color: #f59e0b;
}

.icon-btn.warning:hover:not(:disabled) {
  background: #f59e0b;
  color: #0d0d0d;
  box-shadow: 0 0 16px rgba(245, 158, 11, 0.4);
}

.icon-btn.danger:hover:not(:disabled) {
  border-color: #ef4444;
  background: #ef4444;
  color: #0d0d0d;
  box-shadow: 0 0 16px rgba(239, 68, 68, 0.4);
}

.icon-btn:disabled {
  opacity: 0.4;
  cursor: not-allowed;
}

/* Dialog */
.dialog-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.8);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
  padding: 20px;
}

.dialog-box {
  background: var(--card-bg);
  border: 1px solid var(--card-border);
  border-radius: 12px;
  width: 100%;
  max-width: 800px;
  max-height: 90vh;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.dialog-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 20px 24px;
  border-bottom: 1px solid var(--card-border);
}

.dialog-title {
  margin: 0;
  font-size: 20px;
  font-weight: 700;
  color: var(--app-text-color);
}

.close-btn {
  width: 36px;
  height: 36px;
  border-radius: 8px;
  border: 1px solid var(--card-border);
  background: transparent;
  color: var(--app-text-muted);
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.3s var(--ease-smooth);
}

.close-btn:hover {
  border-color: #ef4444;
  color: #ef4444;
  background: rgba(239, 68, 68, 0.1);
}

.dialog-body {
  padding: 24px;
  overflow-y: auto;
  flex: 1;
}

.form-group {
  margin-bottom: 24px;
}

.form-label {
  display: block;
  font-size: 14px;
  font-weight: 600;
  color: var(--app-text-color);
  margin-bottom: 8px;
}

.form-input {
  width: 100%;
  padding: 12px 16px;
  border: 1px solid var(--card-border);
  border-radius: 8px;
  background: rgba(0, 0, 0, 0.3);
  color: var(--app-text-color);
  font-size: 14px;
  box-sizing: border-box;
  transition: all 0.3s var(--ease-smooth);
  position: relative;
}

.form-input:focus {
  outline: none;
  border-color: var(--neon-green);
  box-shadow: 0 0 0 3px var(--neon-green-dim), 0 0 20px var(--neon-green-glow);
  transform: scale(1.01);
}

.form-input:focus::before {
  content: '';
  position: absolute;
  top: 50%;
  left: 50%;
  width: 100%;
  height: 100%;
  border: 2px solid var(--neon-green);
  border-radius: 8px;
  transform: translate(-50%, -50%) scale(0.8);
  opacity: 0;
  animation: focusRipple 0.5s var(--ease-smooth) forwards;
}

@keyframes focusRipple {
  0% {
    transform: translate(-50%, -50%) scale(0.8);
    opacity: 0.8;
  }
  100% {
    transform: translate(-50%, -50%) scale(1.5);
    opacity: 0;
  }
}

.editor-group {
  margin-bottom: 0;
}

.editor-label {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 12px;
}

.label-text {
  font-size: 14px;
  font-weight: 600;
  color: var(--app-text-color);
}

.import-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 6px 12px;
  border-radius: 6px;
  border: 1px solid var(--card-border);
  background: rgba(0, 0, 0, 0.3);
  color: var(--app-text-muted);
  font-size: 12px;
  cursor: pointer;
  transition: all 0.3s var(--ease-smooth);
}

.import-btn:hover {
  border-color: var(--neon-green);
  color: var(--neon-green);
  background: var(--neon-green-dim);
}

.editor-container {
  border-radius: 10px;
  overflow: hidden;
  background: rgba(0, 0, 0, 0.5);
  border: 1px solid var(--card-border);
}

.dialog-footer {
  display: flex;
  justify-content: flex-end;
  gap: 12px;
  padding: 20px 24px;
  border-top: 1px solid var(--card-border);
}

.btn {
  padding: 10px 20px;
  border-radius: 8px;
  font-size: 14px;
  font-weight: 600;
  cursor: pointer;
  transition: all 0.3s var(--ease-smooth);
  border: none;
}

.btn-secondary {
  background: rgba(0, 0, 0, 0.3);
  color: var(--app-text-color);
  border: 1px solid var(--card-border);
}

.btn-secondary:hover {
  border-color: var(--neon-green);
  background: var(--neon-green-dim);
}

.btn-primary {
  background: var(--neon-green);
  color: #0d0d0d;
}

.btn-primary:hover {
  box-shadow: 0 0 20px var(--neon-green-glow);
  transform: scale(1.05);
}

/* CodeMirror styles in dialog */
:deep(.cm-scroller) {
  overflow: auto;
  background: #0d0d0d;
}

:deep(.cm-content) {
  padding: 20px;
  color: #e5e5e5;
  background: #0d0d0d;
}

:deep(.cm-line) {
  color: #e5e5e5 !important;
}

/* CodeMirror consistency */
:deep(.CodeMirror) {
  background: #0d0d0d !important;
}

:deep(.CodeMirror-scroll) {
  background: #0d0d0d !important;
  color: #39ff14 !important;
}

:deep(.CodeMirror-sizer) {
  background: #0d0d0d !important;
}

:deep(.CodeMirror-gutters) {
  background: #0d0d0d !important;
  border-right: 1px solid var(--card-border) !important;
}

:deep(.CodeMirror-gutter) {
  background: #0d0d0d !important;
}

:deep(.CodeMirror-code) {
  background: #0d0d0d !important;
}

:deep(.CodeMirror-line) {
  background: #0d0d0d !important;
  color: #39ff14 !important;
}

:deep(.cm-gutters) {
  background: rgba(0, 0, 0, 0.4);
  border-right: 1px solid var(--card-border);
}

:deep(.cm-gutterElement) {
  color: #39ff14;
}

:deep(.cm-content) {
  color: #39ff14 !important;
}

@media (max-width: 768px) {
  .profiles-container {
    padding: 24px 16px;
  }

  .profiles-grid {
    grid-template-columns: 1fr;
  }

  .card-content {
    padding: 16px;
    gap: 12px;
  }

  .card-top {
    flex-wrap: wrap;
  }

  .profile-header {
    order: 1;
    flex: 1;
    min-width: 0;
  }

  .status-indicator {
    order: 2;
  }

  .dialog-box {
    max-height: 95vh;
  }
}

@media (max-width: 480px) {
  .icon-btn {
    width: 28px;
    height: 28px;
  }

  .icon-btn svg {
    width: 12px;
    height: 12px;
  }
}
</style>
