<template>
  <div class="page-container">
    <div class="page-header">
      <div class="page-title">
        <h2>客户端配置</h2>
        <span class="subtitle">编辑并同步 frpc 配置文件</span>
      </div>
      <div class="page-actions">
        <el-button type="primary" @click="fetchData">刷新</el-button>
        <el-button type="primary" @click="uploadConfig">上传并重载</el-button>
        <el-button type="success" @click="triggerFileInput">导入文件</el-button>
        <input
          type="file"
          ref="fileInput"
          style="display: none"
          accept=".toml,.ini,.json,.yaml,.yml"
          @change="handleFileChange"
        />
      </div>
    </div>
    <el-card class="editor-card" shadow="never">
      <div class="editor-meta">
        <span>支持 .toml .ini .json .yaml .yml</span>
      </div>
      <el-input
        v-model="textarea"
        type="textarea"
        :autosize="{ minRows: 16, maxRows: 32 }"
        placeholder="frpc 配置内容不能为空..."
        class="config-editor"
      ></el-input>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'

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
    .then((res) => {
      return res.text()
    })
    .then((text) => {
      textarea.value = text
    })
    .catch(() => {
      ElMessage({
        showClose: true,
        message: 'Get configure content from frpc failed!',
        type: 'warning',
      })
    })
}

const uploadConfig = () => {
  ElMessageBox.confirm(
    'This operation will upload your frpc configure file content and hot reload it, do you want to continue?',
    'Notice',
    {
      confirmButtonText: 'Yes',
      cancelButtonText: 'No',
      type: 'warning',
    },
  )
    .then(() => {
      if (textarea.value == '') {
        ElMessage({
          message: 'Configure content can not be empty!',
          type: 'warning',
        })
        return
      }

      fetch('/api/config', {
        credentials: 'include',
        method: 'PUT',
        body: textarea.value,
      })
        .then(() => {
          fetch('/api/reload', { credentials: 'include' })
            .then(() => {
              ElMessage({
                type: 'success',
                message: 'Success',
              })
            })
            .catch((err) => {
              ElMessage({
                showClose: true,
                message: 'Reload frpc configure file error, ' + err,
                type: 'warning',
              })
            })
        })
        .catch(() => {
          ElMessage({
            showClose: true,
            message: 'Put config to frpc and hot reload failed!',
            type: 'warning',
          })
        })
    })
    .catch(() => {
      ElMessage({
        message: 'Canceled',
        type: 'info',
      })
    })
}

fetchData()
</script>

<style>
.page-container {
  background: var(--el-bg-color);
  border: 1px solid var(--el-border-color-lighter);
  border-radius: 14px;
  padding: 24px;
}

.page-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 16px;
  margin-bottom: 20px;
  flex-wrap: wrap;
}

.page-title h2 {
  margin: 0;
  font-size: 22px;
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
  flex-wrap: wrap;
}

.editor-card {
  border-radius: 12px;
}

.editor-meta {
  display: flex;
  justify-content: space-between;
  align-items: center;
  color: var(--el-text-color-secondary);
  font-size: 13px;
  margin-bottom: 12px;
}

.config-editor :deep(.el-textarea__inner) {
  font-family: 'Monaco', 'Menlo', 'Ubuntu Mono', monospace;
  line-height: 1.6;
  background: var(--el-fill-color-light);
  color: var(--el-text-color-primary);
}

@media (max-width: 768px) {
  .page-container {
    padding: 16px;
  }
}
</style>
