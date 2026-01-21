<template>
  <div class="profiles-container">
    <div class="header-actions">
      <h2>Configuration Profiles</h2>
      <el-button type="primary" @click="showCreateDialog">
        <el-icon><Plus /></el-icon> New Profile
      </el-button>
    </div>

    <el-row :gutter="20">
      <el-col
        :xs="24"
        :sm="12"
        :md="8"
        :lg="6"
        v-for="profile in profiles"
        :key="profile.name"
      >
        <el-card
          class="profile-card"
          :class="{ 'active-profile': profile.isActive }"
        >
          <template #header>
            <div class="card-header">
              <span class="profile-name">{{ profile.name }}</span>
              <el-tag v-if="profile.isActive" type="success" size="small"
                >Active</el-tag
              >
            </div>
          </template>

          <div class="profile-info">
            <div class="info-item">
              <span class="label">Server:</span>
              <span class="value"
                >{{ profile.serverAddr }}:{{ profile.serverPort }}</span
              >
            </div>
            <div class="info-item">
              <span class="label">Modified:</span>
              <span class="value">{{ formatDate(profile.lastModified) }}</span>
            </div>
          </div>

          <div class="card-actions">
            <el-tooltip content="Activate this profile" placement="top">
              <el-button
                type="success"
                circle
                :disabled="profile.isActive"
                @click="activateProfile(profile.name)"
              >
                <el-icon><VideoPlay /></el-icon>
              </el-button>
            </el-tooltip>

            <el-tooltip content="Edit configuration" placement="top">
              <el-button type="primary" circle @click="editProfile(profile)">
                <el-icon><Edit /></el-icon>
              </el-button>
            </el-tooltip>

            <el-tooltip content="Delete profile" placement="top">
              <el-button
                type="danger"
                circle
                :disabled="profile.isActive"
                @click="deleteProfile(profile.name)"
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
      :title="dialogMode === 'create' ? 'Create New Profile' : 'Edit Profile'"
      width="60%"
    >
      <el-form :model="currentProfile" label-position="top">
        <el-form-item label="Profile Name" v-if="dialogMode === 'create'">
          <el-input
            v-model="currentProfile.name"
            placeholder="e.g., company-server"
          ></el-input>
        </el-form-item>

        <el-form-item label="Configuration Content">
          <div class="editor-actions">
            <el-button size="small" @click="triggerImport"
              >Import File</el-button
            >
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
            placeholder="Paste your frpc configuration here..."
          ></el-input>
        </el-form-item>
      </el-form>

      <template #footer>
        <span class="dialog-footer">
          <el-button @click="dialogVisible = false">Cancel</el-button>
          <el-button type="primary" @click="saveProfile">Save</el-button>
        </span>
      </template>
    </el-dialog>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Plus, VideoPlay, Edit, Delete } from '@element-plus/icons-vue'

defineOptions({
  name: 'ProfilesPage',
})

interface Profile {
  name: string
  serverAddr: string
  serverPort: number
  lastModified: string
  isActive: boolean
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
  padding: 20px;
}

.header-actions {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 20px;
}

.profile-card {
  margin-bottom: 20px;
  transition: all 0.3s;
}

.profile-card:hover {
  transform: translateY(-5px);
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
}

.active-profile {
  border: 2px solid #67c23a;
}

.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.profile-name {
  font-weight: bold;
  font-size: 16px;
}

.profile-info {
  margin: 15px 0;
  color: #606266;
}

.info-item {
  display: flex;
  justify-content: space-between;
  margin-bottom: 8px;
}

.card-actions {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
  border-top: 1px solid #ebeef5;
  padding-top: 15px;
}

.editor-actions {
  margin-bottom: 10px;
}
</style>
