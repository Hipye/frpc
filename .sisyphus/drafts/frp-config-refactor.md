# Draft: FRP Configuration Refactoring

## User's Request Summary

The user wants to refactor the FRP configuration management system to:
1. Remove redundant validation in apiReload (already validated in LoadClientConfig)
2. Change ServerAddr default from "0.0.0.1" to "" for better error messages
3. Remove redundant file I/O verification in apiPutConfig
4. Add mutex protection for config file writes
5. Add frontend loading state to prevent race conditions
6. Improve error logging with [ERR-SAVE] and [ERR-RELOAD] prefixes
7. Keep validation logs (documented as debug level)

## User Preferences Confirmed

1. **验证策略**：从 apiReload 移除验证（只在 LoadClientConfig 中验证一次）
2. **ServerAddr 默认值**：空字符串 ""（强制用户指定服务器地址，提供清晰错误提示）
3. **原子文件操作**：添加互斥锁保护（不加锁，但确保单线程安全）
4. **前端 Race Condition**：禁用 textarea + 加载状态（最安全，防止编辑并立即显示加载状态）
5. **验证日志**：保留但标注为调试（接受冗余，优先解决其他问题）
6. **错误标识**：使用不同的 HTTP 状态码消息

## Files Mentioned in Plan

1. `client/admin_api.go` - Remove validation, add error prefixes
2. `pkg/config/v1/client.go` - Change ServerAddr default
3. `client/service.go` - Add mutex for config file writes
4. `web/frpc/src/components/ClientConfigure.vue` - Add loading state

## Research in Progress

- Exploring current code structure and line numbers
- Assessing test infrastructure for affected modules

## Questions to Clarify

Waiting for explore agent results to verify:
- Exact line numbers for changes
- Current test infrastructure status
- Any additional patterns that might be affected
