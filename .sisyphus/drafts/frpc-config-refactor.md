# Draft: FRPC Config Handling Refactor

## User's Reported Issues

User reports: "配置导入都有问题" (Configuration import has problems) with ERR flags visible.

Scope: **frpc (client) configuration only, NOT frps (server)**

## Identified Issues

### Issue 1: Redundant File Verification (Race Condition Risk)
**Location**: `client/admin_api.go:346-360`
**Problem**:
```go
writtenContent, readErr := os.ReadFile(svr.configFilePath)
if readErr != nil {
    log.Warnf("[Config Save] Failed to verify written file: %v", readErr)
} else {
    if string(body) != string(writtenContent) {
        log.Warnf("[Config Save] WARNING! Written content differs from original body!")
    }
}
```
- Redundant read operation after write
- In concurrent scenarios, file might be modified between write and read
- Wastes I/O - no functional benefit

### Issue 2: Invalid Default ServerAddr
**Location**: `pkg/config/v1/client.go:83`
```go
c.ServerAddr = util.EmptyOr(c.ServerAddr, "0.0.0.0")
```
**Problem**:
- "0.0.0.0" is a wildcard/broadcast address
- Invalid for client connections (cannot dial to wildcard address)
- validate() at line 107-114 only checks for empty string, not invalid IP
- Results in connection failures

### Issue 3: Double Validation
**Locations**:
- `pkg/config/load.go:262`: `cliCfg.Complete()` called during load
- `client/admin_api.go:119`: `validation.ValidateAllClientConfig()` called in apiReload

**Problem**:
- Validates config twice - once in LoadClientConfig (Complete), once in apiReload (ValidateAllClientConfig)
- Wastes CPU cycles
- Potential for inconsistent validation results

### Issue 4: Frontend Race Condition
**Location**: `web/frpc/src/components/ClientConfigure.vue:46-50`
```typescript
fetch('/api/config', {
  credentials: 'include',
  method: 'PUT',
  body: textarea.value,  // Uses current textarea value
})
```
**Problem**:
- User clicks "Yes" to confirm
- Between confirmation and first fetch completing, user can modify textarea.value
- No data snapshot - race between UI state and network request

## Refactor Requirements

### Goal
"ulw 彻底重构前后端文件读取保存逻辑 高效快速" - Completely refactor frontend and backend file reading/saving logic for high efficiency and speed

### Specific Requirements
1. **High Efficiency**: Optimize I/O operations, eliminate redundant operations
2. **Race Condition Prevention**: Add proper synchronization and data snapshots
3. **Clear Error Indication**: Use ERR flags consistently, distinct messages for save vs reload failures
4. **Fix Default Values**: Correct invalid ServerAddr default
5. **Single Validation**: Validate config only once during reload flow
6. **Atomic Operations**: Ensure config file operations are atomic
7. **Robust Error Handling**: Clear, actionable error messages with stage identification

### Constraints
1. Scope: Only frpc (client) configuration, NOT frps (server)
2. Maintain backward compatibility: Don't break existing functionality
3. Keep debugging logs: Preserve recent additions for diagnostics
4. No breaking API changes: Maintain current API interface

## Open Questions to Ask User

1. **Validation Strategy**: Should we remove the second validation in apiReload entirely, or should LoadClientConfig skip the Complete() call when called from apiReload context?
   - **Option A**: Remove `validation.ValidateAllClientConfig()` in apiReload (keep only LoadClientConfig's validation)
   - **Option B**: Add a flag to LoadClientConfig to skip Complete() when called from apiReload

2. **ServerAddr Default**: What should be the valid default be? Options:
   - **Option A**: Empty string (force user to specify, better UX with clear error)
   - **Option B**: "127.0.0.1" (localhost - common for testing)
   - **Option C**: Keep "0.0.0.0" but improve validate() to reject it

3. **Atomic File Writes**: Should we implement full atomic writes with temp file + rename pattern?
   - **Yes**: Ensures data integrity, prevents partial writes, uses `os.WriteFile(temp) + os.Rename(temp, target)`
   - **No**: Keep current `os.WriteFile` approach (simpler, less code change)

4. **Frontend Snapshot**: Should we:
   - **Option A**: Add a loading state to disable textarea during upload (UI blocking)
   - **Option B**: Snapshot config value at confirmation time (data isolation)
   - **Option C**: Both (most robust)

5. **Verification Logs**: Should we keep the written content verification logs (lines 346-360)?
   - **Option A**: Remove entirely (save I/O, simpler code)
   - **Option B**: Keep logs but remove redundant read (just log what was written)
   - **Option C**: Keep as-is (for debugging, but accept the redundancy)

6. **ERR Flag Usage**: How should we distinguish save errors vs reload errors in UI?
   - Use different prefixes in log messages: `[ERR-SAVE]` vs `[ERR-RELOAD]`
   - Different HTTP status codes or error message formats

## Pending Research
- Waiting for explore agent results on current codebase patterns
- Waiting for librarian agent results on best practices
