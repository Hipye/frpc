<template>
  <div class="configure-container">
    <div class="page-header animate-slide-in-up">
      <div class="page-title">
        <h2 class="text-gradient">Client Configuration</h2>
        <span class="subtitle">Edit and sync your frpc configuration</span>
      </div>
    </div>

    <div class="editor-wrapper stagger-item">
      <div class="editor-header">
        <div class="file-info">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" width="20" height="20" class="text-neon">
            <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 12h6m-6 4h6m2 5H7a2 2 0 01-2-2V5a2 2 0 012-2h5.586a1 1 0 01.707.293l5.414 5.414a1 1 0 01.293.707V19a2 2 0 01-2 2z" />
          </svg>
          <span class="mono">frpc.toml</span>
        </div>
        <div class="editor-actions">
           <button @click="fetchData" class="action-btn cursor-pointer" :disabled="loading || isUploading" title="Refresh">
            <svg v-if="!loading" viewBox="0 0 24 24" fill="none" stroke="currentColor" width="18" height="18">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.582m0 0a8.003 8.003 0 01-15.357 2m15.357 2H15" />
            </svg>
            <svg v-else viewBox="0 0 24 24" fill="none" stroke="currentColor" width="18" height="18" class="animate-spin">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.582m0 0a8.003 8.003 0 01-15.357 2m15.357 2H15" />
            </svg>
          </button>
          <button @click="triggerFileInput" class="action-btn cursor-pointer" title="Import Config">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" width="18" height="18">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M4 16v1a3 3 0 003 3h10a3 3 0 003-3v-1m-4-8l-4-4m0 0L8 8m4-4v12" />
            </svg>
          </button>
          <button @click="uploadConfig" class="action-btn action-btn-primary cursor-pointer" title="Save & Reload">
            <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" width="18" height="18">
              <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M5 13l4 4L19 7" />
            </svg>
          </button>
          <input
            type="file"
            ref="fileInput"
            style="display: none"
            accept=".toml,.ini,.json,.yaml,.yml"
            @change="handleFileChange"
          />
        </div>
      </div>
      <div class="editor-meta">Supported: TOML, INI, JSON, YAML</div>
      <div class="editor-content">
        <codemirror
          v-model="textarea"
          placeholder="Configuration content cannot be empty..."
          :style="{ height: '500px' }"
          :autofocus="true"
          :indent-with-tab="true"
          :tab-size="2"
          :extensions="extensions"
        />
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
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

const textarea = ref('')
const fileInput = ref<HTMLInputElement | null>(null)
const loading = ref(false)
const isUploading = ref(false)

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
          offset: 80,
        })
      }
    }
    reader.readAsText(file)
    target.value = ''
  }
}

const fetchData = async () => {
  if (loading.value || isUploading.value) {
    return
  }
  loading.value = true
  try {
    const response = await fetch('/api/config', { credentials: 'include' })
    const text = await response.text()
    textarea.value = text
    ElMessage.success({
      message: 'Configuration loaded successfully',
      offset: 80,
    })
  } catch {
    ElMessage.warning({
      message: 'Failed to fetch configuration',
      offset: 80,
    })
  } finally {
    loading.value = false
  }
}

const uploadConfig = () => {
  console.log('[Config Import] Starting configuration import process')
  console.log('[Config Import] Configuration length:', textarea.value?.length || 0, 'characters')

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
      console.log('[Config Import] User confirmed')

      if (!textarea.value || textarea.value.trim() === '') {
        console.warn('[Config Import] Configuration is empty')
        ElMessage.warning({
          message: 'Configuration cannot be empty',
          offset: 80,
        })
        return
      }

      console.log('[Config Import] Starting to save configuration to server')

      fetch('/api/config', {
        credentials: 'include',
        method: 'PUT',
        body: textarea.value,
      })
        .then((response) => {
          console.log('[Config Import] Save API response status:', response.status, response.statusText)
          if (!response.ok) {
            return response.text().then((text) => {
              console.error('[Config Import] Save failed:', text)
              throw new Error(`Save configuration failed (HTTP ${response.status}): ${text || 'Unknown error'}`)
            })
          }
          console.log('[Config Import] Configuration saved successfully')
          return response
        })
        .then(() => {
          console.log('[Config Import] Starting to reload frpc')
          return fetch('/api/reload', { credentials: 'include' })
        })
        .then((response) => {
          console.log('[Config Import] Reload API response status:', response.status, response.statusText)
          if (!response.ok) {
            return response.text().then((text) => {
              console.error('[Config Import] Reload failed:', text)
              throw new Error(`Reload frpc failed (HTTP ${response.status}): ${text || 'Unknown error'}`)
            })
          }
          console.log('[Config Import] Reload successful')
          return response
        })
        .then(() => {
          console.log('[Config Import] Configuration import completed successfully')
          ElMessage.success({
            message: 'Configuration updated and reloaded successfully',
            offset: 80,
          })
        })
        .catch((err) => {
          console.error('[Config Import] Error:', err)
          ElMessage.error({
            message: err.message || 'Failed to reload: ' + err,
            offset: 80,
          })
        })
    })
    .catch(() => {
      console.log('[Config Import] User cancelled')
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
  padding: 40px 24px;
  max-width: 1400px;
  margin: 0 auto;
  width: 100%;
  box-sizing: border-box;
}

.page-header {
  text-align: left;
}

.page-title h2 {
  font-size: clamp(32px, 5vw, 42px);
  font-weight: 800;
  margin-bottom: 12px;
}

.subtitle {
  color: var(--app-text-muted);
  font-size: 16px;
  margin: 0;
}

.editor-wrapper {
  background: var(--card-bg);
  border: 1px solid var(--card-border);
  border-radius: 12px;
  overflow: hidden;
  transition: all 0.3s var(--ease-smooth);
}

.editor-wrapper:hover {
  border-color: var(--neon-green);
  box-shadow: 0 12px 32px var(--neon-green-glow);
}

.editor-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 16px 20px;
  background: rgba(0, 0, 0, 0.3);
  border-bottom: 1px solid var(--card-border);
}

.file-info {
  display: flex;
  align-items: center;
  gap: 12px;
  font-weight: 700;
  font-size: 14px;
  color: var(--app-text-color);
}

.editor-actions {
  display: flex;
  gap: 8px;
}

.action-btn {
  width: 36px;
  height: 36px;
  border: 1px solid var(--card-border);
  border-radius: 8px;
  background: transparent;
  color: var(--app-text-muted);
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.3s var(--ease-smooth);
}

.action-btn:hover:not(:disabled) {
  border-color: var(--neon-green);
  color: var(--neon-green);
  background: var(--neon-green-dim);
  transform: scale(1.05);
}

.action-btn-primary {
  border-color: var(--neon-green);
  color: var(--neon-green);
  background: var(--neon-green-dim);
}

.action-btn-primary:hover:not(:disabled) {
  background: var(--neon-green);
  color: #0d0d0d;
  box-shadow: 0 0 16px var(--neon-green-glow);
  transform: scale(1.05);
}

.action-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.editor-meta {
  padding: 10px 20px;
  font-size: 12px;
  color: var(--app-text-muted);
  font-weight: 500;
  border-bottom: 1px solid var(--card-border);
}

.editor-content {
  background: rgba(0, 0, 0, 0.5);
}

:deep(.cm-editor) {
  font-size: 14px;
  font-family: var(--font-mono);
  height: 100%;
}

:deep(.cm-scroller) {
  overflow: auto;
  background: #0d0d0d;
}

:deep(.cm-content) {
  padding: 20px;
  color: #e5e5e5;
  background: #0d0d0d;
}

/* CodeMirror scroll area consistency */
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

:deep(.cm-line) {
  color: #39ff14 !important;
}

:deep(.cm-gutterElement) {
  color: #39ff14;
}

:deep(.cm-content) {
  color: #39ff14 !important;
}

:deep(.cm-content) {
  padding: 20px;
}

:deep(.cm-gutters) {
  background: rgba(0, 0, 0, 0.4);
  border-right: 1px solid var(--card-border);
}

:deep(.cm-gutterElement) {
  color: var(--app-text-muted);
  font-size: 12px;
}

:deep(.cm-cursor) {
  border-left-color: var(--neon-green);
}

:deep(.cm-focused) {
  outline: none;
}

:deep(.cm-selectionBackground) {
  background: var(--neon-green-dim) !important;
}

.animate-spin {
  animation: spin 1s linear infinite;
}

@keyframes spin {
  from {
    transform: rotate(0deg);
  }
  to {
    transform: rotate(360deg);
  }
}

@media (max-width: 768px) {
  .configure-container {
    padding: 24px 16px;
    gap: 24px;
  }

  .editor-header {
    flex-direction: column;
    gap: 16px;
    align-items: flex-start;
  }
}
</style>
