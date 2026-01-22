<template>
  <div class="page-container">
    <div class="page-header">
      <div class="page-title">
        <h2>运行状态</h2>
        <span class="subtitle">查看当前代理连接与转发状态</span>
      </div>
    </div>
    <el-card class="table-card" shadow="never">
      <el-table
        :data="status"
        stripe
        style="width: 100%"
        :default-sort="{ prop: 'type', order: 'ascending' }"
      >
        <el-table-column prop="name" label="name" sortable></el-table-column>
        <el-table-column
          prop="type"
          label="type"
          width="150"
          sortable
        ></el-table-column>
        <el-table-column
          prop="local_addr"
          label="local address"
          width="200"
          sortable
        ></el-table-column>
        <el-table-column
          prop="plugin"
          label="plugin"
          width="200"
          sortable
        ></el-table-column>
        <el-table-column
          prop="remote_addr"
          label="remote address"
          sortable
        ></el-table-column>
        <el-table-column
          prop="status"
          label="status"
          width="150"
          sortable
        ></el-table-column>
        <el-table-column prop="err" label="info"></el-table-column>
      </el-table>
    </el-card>
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import { ElMessage } from 'element-plus'

let status = ref<any[]>([])

const fetchData = () => {
  fetch('/api/status', { credentials: 'include' })
    .then((res) => {
      return res.json()
    })
    .then((json) => {
      status.value = new Array()
      for (let key in json) {
        for (let ps of json[key]) {
          console.log(ps)
          status.value.push(ps)
        }
      }
    })
    .catch((err) => {
      ElMessage({
        showClose: true,
        message: 'Get status info from frpc failed!' + err,
        type: 'warning',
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

.table-card {
  border-radius: 12px;
}

.table-card :deep(.el-table) {
  font-size: 14px;
}

@media (max-width: 768px) {
  .page-container {
    padding: 16px;
  }
}
</style>
