<template>
  <div class="configure-container">
    <div class="page-header glass-card border-gradient">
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

    <div class="editor-wrapper glass-card border-gradient">
      <div class="editor-header glass-card">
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
  gap: 40px;
}

.page-header {
  padding: 24px 32px;
  border-radius: 24px;
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex-wrap: wrap;
  gap: 24px;
}

.page-title h2 {
  font-size: 32px;
  font-weight: 800;
  letter-spacing: -0.5px;
  margin: 0;
}

.subtitle {
  color: var(--app-text-muted);
  font-size: 15px;
  margin-top: 8px;
  font-weight: 500;
}

.page-actions {
  display: flex;
  gap: 14px;
}

.page-actions .el-button {
  border-radius: 12px;
  font-weight: 600;
  padding: 12px 24px;
  transition: all 0.3s var(--ease-spring);
}

.page-actions .el-button:hover {
  transform: translateY(-2px);
  box-shadow: 0 8px 20px rgba(0, 0, 0, 0.15);
}

.page-actions .el-button--primary {
  background: var(--gradient-primary);
  border: none;
  color: white;
  box-shadow: 0 4px 16px rgba(102, 126, 234, 0.4);
}

.page-actions .el-button--primary:hover {
  background: var(--gradient-primary);
  transform: translateY(-2px) scale(1.02);
  box-shadow: 0 8px 24px rgba(102, 126, 234, 0.5);
}

.page-actions .el-button--success {
  background: var(--gradient-success);
  border: none;
  color: white;
  box-shadow: 0 4px 16px rgba(16, 185, 129, 0.4);
}

.page-actions .el-button--success:hover {
  background: var(--gradient-success);
  transform: translateY(-2px) scale(1.02);
  box-shadow: 0 8px 24px rgba(16, 185, 129, 0.5);
}

.editor-wrapper {
  padding: 6px;
  border-radius: 24px;
  overflow: hidden;
  transition: all 0.4s var(--ease-spring);
}

.editor-wrapper:hover {
  transform: translateY(-4px);
  box-shadow: 0 24px 48px rgba(0, 0, 0, 0.15);
}

.editor-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 20px 28px;
  border-radius: 18px 18px 0 0;
  background: rgba(255, 255, 255, 0.4);
  backdrop-filter: blur(12px);
  border: 1px solid rgba(255, 255, 255, 0.5);
  border-bottom: none;
}

html.dark .editor-header {
  background: rgba(30, 41, 59, 0.5);
  border-color: rgba(255, 255, 255, 0.1);
}

.file-info {
  display: flex;
  align-items: center;
  gap: 12px;
  font-weight: 800;
  font-family: var(--font-mono);
  font-size: 15px;
  color: var(--app-text-color);
}

.editor-meta {
  font-size: 12px;
  color: var(--app-text-muted);
  font-weight: 600;
  padding: 6px 14px;
  border-radius: 10px;
  background: rgba(0, 0, 0, 0.05);
}

html.dark .editor-meta {
  background: rgba(255, 255, 255, 0.05);
}

.editor-container {
  border-radius: 0;
  overflow: hidden;
  background: rgba(0, 0, 0, 0.3);
}

:deep(.cm-editor) {
  font-size: 14px;
  font-family: var(--font-mono);
}

:deep(.cm-scroller) {
  overflow: auto;
}

:deep(.cm-content) {
  padding: 20px;
}

:deep(.cm-gutters) {
  background: rgba(0, 0, 0, 0.2);
  border-right: 1px solid rgba(255, 255, 255, 0.1);
}

html.dark :deep(.cm-gutters) {
  background: rgba(0, 0, 0, 0.4);
  border-right-color: rgba(255, 255, 255, 0.05);
}

:deep(.cm-gutterElement) {
  color: var(--app-text-muted);
  font-size: 12px;
}
</style>
