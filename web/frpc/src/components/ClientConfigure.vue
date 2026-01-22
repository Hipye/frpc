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
        <div class="editor-meta">
          Supported: TOML, INI, JSON, YAML
        </div>
      </div>
      <el-input
        v-model="textarea"
        type="textarea"
        :autosize="{ minRows: 20, maxRows: 40 }"
        placeholder="Configuration content cannot be empty..."
        class="config-editor"
        spellcheck="false"
      ></el-input>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Refresh, Upload, Check, Document } from '@element-plus/icons-vue'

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
  gap: 24px;
}

.page-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex-wrap: wrap;
  gap: 16px;
}

.page-title h2 {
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

.page-actions {
  display: flex;
  gap: 12px;
}

.editor-wrapper {
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-lighter);
  border-radius: 12px;
  overflow: hidden;
  box-shadow: 0 4px 6px -1px rgba(0, 0, 0, 0.05);
}

.editor-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 12px 20px;
  background: var(--el-fill-color-light);
  border-bottom: 1px solid var(--el-border-color-lighter);
}

.file-info {
  display: flex;
  align-items: center;
  gap: 8px;
  color: var(--el-text-color-primary);
  font-weight: 600;
  font-family: var(--font-mono);
}

.editor-meta {
  font-size: 12px;
  color: var(--el-text-color-secondary);
}

.config-editor :deep(.el-textarea__inner) {
  font-family: 'JetBrains Mono', 'Fira Code', 'Monaco', monospace;
  font-size: 14px;
  line-height: 1.6;
  background: var(--el-bg-color);
  color: var(--el-text-color-primary);
  border: none;
  padding: 20px;
  border-radius: 0;
}

.config-editor :deep(.el-textarea__inner:focus) {
  box-shadow: none;
}
</style>
