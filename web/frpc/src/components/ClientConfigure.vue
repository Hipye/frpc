<template>
  <div class="configure-container">
    <div class="page-header">
      <div class="page-title">
        <h2>Client Configuration</h2>
        <span class="subtitle">Edit and sync your frpc configuration</span>
      </div>
      <div class="page-actions">
        <el-button @click="fetchData" plain>
          <el-icon class="el-icon--left"><Refresh /></el-icon> Refresh
        </el-button>
        <el-button type="success" @click="triggerFileInput" plain>
          <el-icon class="el-icon--left"><Upload /></el-icon> Import
        </el-button>
        <el-button type="primary" @click="uploadConfig">
          <el-icon class="el-icon--left"><Check /></el-icon> Save & Reload
        </el-button>
        <input
          type="file"
          ref="fileInput"
          style="display: none"
          accept=".toml,.ini,.json,.yaml,.yml"
          @change="handleFileChange"
        />
      </div>
    </div>

    <div class="editor-wrapper">
      <div class="editor-header">
        <div class="file-info">
          <el-icon><Document /></el-icon>
          <span>frpc.toml</span>
        </div>
        <div class="editor-meta">Supported: TOML, INI, JSON, YAML</div>
      </div>
      <codemirror
        v-model="textarea"
        placeholder="Configuration content cannot be empty..."
        :style="{ height: '400px' }"
        :autofocus="true"
        :indent-with-tab="true"
        :tab-size="2"
        :extensions="extensions"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Refresh, Upload, Check, Document } from '@element-plus/icons-vue'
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

let textarea = ref('')
const fileInput = ref<HTMLInputElement | null>(null)

const triggerFileInput = () => {
  fileInput.value?.click()
}

const handleFileChange = (event: Event) => {
  const target = event.target as HTMLInputElement
  if (target.files && target.files.length > 0) {
    const file = target.files[0]
    const reader = new FileReader()
    reader.onload = (e) => {
      if (e.target?.result) {
        textarea.value = e.target.result as string
        ElMessage({
          type: 'success',
          message: 'File imported successfully',
        })
      }
    }
    reader.readAsText(file)
    target.value = ''
  }
}

const fetchData = () => {
  fetch('/api/config', { credentials: 'include' })
    .then((res) => res.text())
    .then((text) => {
      textarea.value = text
    })
    .catch(() => {
      ElMessage.warning('Failed to fetch configuration')
    })
}

const uploadConfig = () => {
  ElMessageBox.confirm(
    'This will upload your configuration and reload frpc. Continue?',
    'Confirm Reload',
    {
      confirmButtonText: 'Yes, Reload',
      cancelButtonText: 'Cancel',
      type: 'warning',
    },
  )
    .then(() => {
      if (!textarea.value) {
        ElMessage.warning('Configuration cannot be empty')
        return
      }

      fetch('/api/config', {
        credentials: 'include',
        method: 'PUT',
        body: textarea.value,
      })
        .then(() => {
          return fetch('/api/reload', { credentials: 'include' })
        })
        .then(() => {
          ElMessage.success('Configuration updated and reloaded successfully')
        })
        .catch((err) => {
          ElMessage.error('Failed to reload: ' + err)
        })
    })
    .catch(() => {
      // Cancelled
    })
}

fetchData()
</script>

<style scoped>
.configure-container {
  display: flex;
  flex-direction: column;
  gap: 32px;
}

.page-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex-wrap: wrap;
  gap: 20px;
}

.page-title h2 {
  font-size: 28px;
  font-weight: 700;
  color: var(--el-text-color-primary);
  letter-spacing: -0.5px;
}

.subtitle {
  color: var(--app-text-muted);
  font-size: 14px;
  margin-top: 4px;
}

.page-actions {
  display: flex;
  gap: 12px;
}

.editor-wrapper {
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-lighter);
  border-radius: 20px;
  overflow: hidden;
  box-shadow: var(--glass-shadow);
  transition: all 0.3s ease;
}

.editor-wrapper:hover {
  box-shadow: 0 20px 40px -15px rgba(0, 0, 0, 0.1);
  border-color: var(--el-color-primary-light-7);
}

.editor-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 24px;
  background: var(--el-fill-color-light);
  border-bottom: 1px solid var(--el-border-color-lighter);
}

.file-info {
  display: flex;
  align-items: center;
  gap: 10px;
  color: var(--el-text-color-primary);
  font-weight: 700;
  font-family: var(--font-mono);
}

.editor-meta {
  font-size: 12px;
  color: var(--app-text-muted);
  font-weight: 500;
}

:deep(.cm-editor) {
  font-size: 14px;
  font-family: var(--font-mono);
}
</style>
