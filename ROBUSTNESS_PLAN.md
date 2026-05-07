# frp Robustness Improvement Plan

## Critical Issues (Fix Immediately)

### 1. Add Panic Recovery to Entry Points
- [ ] `cmd/frpc/main.go` - Add defer recover() in main()
- [ ] `cmd/frps/main.go` - Add defer recover() in main()

### 2. Replace Explicit Panics with Error Returns
- [ ] `pkg/plugin/visitor/plugin.go:49` - Return error instead of panic
- [ ] `pkg/plugin/client/plugin.go:43` - Return error instead of panic
- [ ] `pkg/auth/oidc.go:214` - Return error instead of panic
- [ ] `cmd/frpc/sub/proxy.go:51,62` - Return error for unsupported types

### 3. Fix Unsafe Type Assertions
- [ ] `pkg/config/legacy/proxy.go:66` - Add ok check
- [ ] `pkg/config/legacy/visitor.go:55` - Add ok check
- [ ] `pkg/config/v1/proxy.go:249` - Add ok check
- [ ] `pkg/config/v1/visitor.go:138` - Add ok check
- [ ] `pkg/config/v1/proxy_plugin.go:85` - Add ok check
- [ ] `pkg/config/v1/visitor_plugin.go:63` - Add ok check

### 4. Fix Race Condition in client/service.go
- [ ] `keepControllerWorking()` - Add ctlMu.RLock() before accessing svr.ctl
- [ ] `UpdateCommonConfig()` - Protect ctl.Close() with ctlMu.Lock()

### 5. Add Input Size Limits
- [ ] `client/admin_api.go` - Add MaxBytesReader for HTTP bodies
- [ ] `pkg/msg/ctl.go` - Add max message size limit
- [ ] `pkg/vnet/message.go` - Add max message size limit (4GB → 10MB)

## Medium Priority Issues

### 6. Handle Discarded Errors
- [ ] `cmd/frpc/sub/root.go:79` - Log or handle runMultipleClients error
- [ ] `pkg/util/vhost/http.go:261` - Log NotFoundResponse error
- [ ] `pkg/msg/handler.go:59` - Log WriteMsg error

### 7. Complete Config Validation
- [ ] `pkg/config/v1/client.go` - Validate ServerAddr format, ServerPort range
- [ ] `pkg/config/v1/server.go` - Validate BindAddr format, port ranges
- [ ] `pkg/config/v1/proxy.go` - Validate localPort/remotePort ranges, localIP format

### 8. Add Network Timeouts
- [ ] `client/proxy/xtcp.go` - Add timeout context to net.DialUDP
- [ ] `pkg/plugin/client/http_proxy.go` - Add timeouts to all Dial calls

### 9. Replace os.Exit() with Proper Error Handling
- [ ] `cmd/frpc/sub/proxy.go` - Remove os.Exit(1) calls (lines 79,86,93,98,111,117,124,129)
- [ ] Add graceful shutdown handling

## Code Quality Improvements

### 10. Add Bounds Checking
- [ ] `pkg/config/load.go` - Check slice length before array access

### 11. Add Panic Recovery to Goroutines
- [ ] `client/service.go` - Add defer recover() in service initialization
- [ ] `client/control.go` - Add defer recover() in connection management
- [ ] `client/proxy/proxy.go` - Add defer recover() in proxy handlers

### 12. Ensure Context Cancellation
- [ ] Review all blocking operations - Add ctx.Done() checks
- [ ] Add timeout contexts to long-running operations

## Testing & Validation

- [ ] Run `go test -race ./...` to detect race conditions
- [ ] Add fuzz tests for message parsing (pkg/msg/, pkg/vnet/)
- [ ] Add chaos testing for network failures
- [ ] Add tests for oversized/invalid inputs

## Monitoring & Observability

- [ ] Add panic metrics/counters
- [ ] Add slow operation logging
- [ ] Add resource leak detection (goroutine count, open connections)
- [ ] Add health check endpoints for internal state

## Documentation

- [ ] Document error handling patterns
- [ ] Add robustness guidelines to AGENTS.md
- [ ] Document recovery behavior in README
- [ ] Add troubleshooting guide for common crashes
