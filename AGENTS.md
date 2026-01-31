# AGENTS.md

This file provides guidance for AI agents working with the frp codebase.

## Development Environment Setup

### Prerequisites

- Go 1.24.0 or later
- Git
- Make

### Essential Tools Installation

```bash
# Install golangci-lint for static analysis
go install github.com/golangci/golangci-lint/cmd/golangci-lint@latest

# Install test coverage tool (usually included with Go)
go install golang.org/x/tools/cmd/cover@latest

# Install ginkgo for E2E testing
go install github.com/onsi/ginkgo/v2/ginkgo@latest
```

### Pre-commit Hook Configuration

Create a pre-commit hook to maintain code quality:

```bash
# Create .git/hooks/pre-commit
cat > .git/hooks/pre-commit << 'EOF'
#!/bin/sh
set -e

echo "Running code quality checks..."
make fmt
make vet
make test-coverage

if [ $? -ne 0 ]; then
    echo "Pre-commit checks failed. Please fix the issues before committing."
    exit 1
fi

echo "Pre-commit checks passed!"
EOF

chmod +x .git/hooks/pre-commit
```

### Test Coverage Checks

```bash
# Generate coverage report
go test -coverprofile=coverage.out ./...

# View coverage percentage
go tool cover -func=coverage.out | grep total

# Generate HTML coverage report
go tool cover -html=coverage.out -o coverage.html

# Check coverage for specific packages with minimum threshold
go test -coverprofile=coverage.out ./pkg/transport/
go tool cover -func=coverage.out | grep total
```

### Performance Testing

```bash
# Run benchmarks
go test -bench=. -benchmem ./pkg/transport/

# Run specific benchmark
go test -bench=TestTLSEstablishement -benchmem ./pkg/transport/
```

### Virtual Network Debugging

```bash
# Enable virtual network debug mode
FRP_VNET_DEBUG=1 frps -c frps.toml

# Enable trace logging for detailed debugging
DEBUG=true LOG_LEVEL=trace frps -c frps.toml
```

## Optimization Best Practices

1. **Connection Management**: Use connection pools to reduce overhead
2. **Protocol Selection**: Choose QUIC for high-latency networks
3. **Resource Limiting**: Configure bandwidth limits appropriately
4. **TLS Optimization**: Enable TLS with proper certificate validation
5. **Memory Management**: Utilize sync.Pool for buffer reuse

## Performance Tuning Guidelines

### Connection Pooling

```
transport.poolCount = 5           # Number of connections per proxy
transport.maxPoolCount = 10       # Maximum pool size on server
```

### Bandwidth Limiting

```toml
# Client-side limit
transport.bandwidthLimit = "1MB"
transport.bandwidthLimitMode = "client"

# Server-side limit
transport.maxPoolCount = 5
```

### TLS Configuration

```toml
[transport.tls]
enable = true
certFile = "server.crt"
keyFile = "server.key"
trustedCaFile = "ca.crt"
force = true  # Require TLS
```

## Build, Test, and Quality Commands

### Build Commands
```bash
# Build client binary
make frpc

# Build server binary (requires manual go build)
env CGO_ENABLED=0 go build -trimpath -ldflags "-s -w" -tags frpc -o bin/frps ./cmd/frps

# Build both
make build

# Cross-compile for all platforms
make -f Makefile.cross-compiles
```

### Testing Commands
```bash
# Run all unit tests with coverage
make test

# Run unit tests for specific packages
go test -v --cover ./client/proxy/...
go test -v --cover ./server/proxy/...
go test -v --cover ./pkg/config/...
go test -v ./pkg/auth/...

# Run single test file
go test -v ./path/to/package -run TestFunctionName

# Run e2e tests (requires ginkgo)
make e2e

# Run with debug logging
DEBUG=true LOG_LEVEL=trace ./hack/run-e2e.sh

# Full test suite
make alltest  # runs vet, unit tests, and e2e tests
```

### Code Quality Commands
```bash
# Format code (basic)
make fmt

# Format code (strict with gofumpt)
make fmt-more

# Organize imports (gci)
make gci

# Run linter
make vet
golangci-lint run  # or: golangci-lint run --new-from-rev=HEAD~1

# Run specific linters
go vet ./...
golangci-lint run ./client/...

# Run linters with specific exclusions
# Test files and generated files have custom linter exclusions
# See .golangci.yml for full configuration
```

### Linting Configuration
- **Line length limit**: 160 characters (enforced by lll linter)
- **Import organization**: Three groups enforced by gci (standard, default, prefix)
- **Enabled linters**: asciicheck, copyloopvar, errcheck, gocritic, gosec, govet, ineffassign, lll, makezero, misspell, prealloc, predeclared, revive, staticcheck, unconvert, unparam, unused
- **Formatters**: gci, gofumpt, goimports
- **Exclusions**: Test files (`*_test.go`), generated files, and specific patterns have relaxed linting rules

## Code Style Guidelines

### Import Organization
Imports are organized in three groups with gci:
1. Standard library (`fmt`, `net`, `context`, etc.)
2. Third-party dependencies
3. Internal packages (`github.com/fatedier/frp/...`)

Example:
```go
import (
    "context"
    "net"
    "time"
    
    "github.com/gorilla/mux"
    "github.com/samber/lo"
    
    v1 "github.com/fatedier/frp/pkg/config/v1"
    "github.com/fatedier/frp/pkg/util/log"
    netpkg "github.com/fatedier/frp/pkg/util/net"
)
```

### Naming Conventions
- **Packages**: Short, lowercase, no underscores (e.g., `proxy`, `transport`, `xlog`)
- **Structs**: PascalCase (e.g., `ClientConfig`, `BaseProxy`)
- **Functions**: PascalCase for exported, camelCase for internal (e.g., `NewService`, `connectServer`)
- **Variables**: camelCase (e.g., `serverAddr`, `workConn`)
- **Constants**: PascalCase or UPPER_SNAKE_CASE for exported constants
- **Interfaces**: Descriptive names ending with "er" or "Interface" (e.g., `Connector`, `Proxy`, `AuthVerifier`)

### Error Handling
- Always check errors immediately: `if err != nil { return err }`
- Use `require.NoError(t, err)` in tests
- Wrap errors with context: `fmt.Errorf("connecting to server: %w", err)`
- Don't use `log.Fatal` in library code; return errors instead
- Use `xl.Warnf` for recoverable errors, `xl.Errorf` for critical errors

### Logging
- Use `xlog` package for structured logging
- Get logger from context: `xl := xlog.FromContextSafe(ctx)`
- Log levels:
  - `Tracef`: Very detailed debugging
  - `Debugf`: Diagnostic information
  - `Infof`: Normal operational messages
  - `Warnf`: Recoverable issues
  - `Errorf`: Critical errors
- Use `xl.Debugf("message: %v", arg)` pattern

### Context Usage
- Pass `context.Context` as first parameter in long-running operations
- Use `ctx.Done()` for cancellation checks
- Always propagate context to downstream calls
- Use `context.Background()` only at entry points (main, tests)

### Struct Organization
- Group related fields together
- Use comments for exported fields
- Embed common config structs (e.g., `ClientCommonConfig`)
- Order fields: metadata, config, state, mutex

Example:
```go
type Service struct {
    // Configuration
    cfg *v1.ClientCommonConfig
    
    // Runtime state
    conn net.Conn
    mu   sync.RWMutex
    
    // Sub-components
    pm *proxy.Manager
    vm *visitor.Manager
    
    // Context
    ctx context.Context
}
```

### Function Patterns
- Return `(value, error)` for operations that can fail
- Use `error` return type for constructors that can fail
- Keep functions focused and small (< 50 lines ideally)
- Use receiver methods for operations on types
- Prefer value receivers for immutable operations

### Testing Patterns
- Use `testify/require` for assertions (fail fast)
- Use `testify/assert` for non-fatal checks
- Table-driven tests for multiple scenarios
- Mock external dependencies
- Test file naming: `*_test.go` in same package
- Test function naming: `TestFunctionName`

Example:
```go
func TestClientConfigComplete(t *testing.T) {
    require := require.New(t)
    c := &ClientConfig{}
    err := c.Complete()
    require.NoError(err)
    require.EqualValues("token", c.Auth.Method)
}
```

### Configuration Patterns
- Use TOML/YAML/JSON tags
- Provide defaults in `Complete()` method
- Validate in `Validate()` method
- Use pointers for optional fields with `lo.FromPtr()` helper
- Document all exported fields

Example:
```go
type ClientConfig struct {
    ServerAddr string `json:"serverAddr,omitempty"`
    ServerPort int    `json:"serverPort,omitempty"`
}

func (c *ClientConfig) Complete() error {
    if c.ServerAddr == "" {
        c.ServerAddr = "127.0.0.1"
    }
    if c.ServerPort == 0 {
        c.ServerPort = 7000
    }
    return nil
}
```

### Concurrency Patterns
- Use `sync.RWMutex` for read-mostly data structures
- Use `sync.Once` for initialization
- Use channels for goroutine communication
- Use `context.WithCancel()` for cancellation
- Prefer `errgroup.Group` for managing multiple goroutines

### Common Patterns in frp

**Connection Flow:**
```go
// 1. Create connector
connector := NewConnector(ctx, cfg)

// 2. Connect to server
conn, err := connector.Connect()
if err != nil {
    return fmt.Errorf("connect: %w", err)
}

// 3. Send message
msg := &msg.Login{}
if err := transport.SendMessage(conn, msg); err != nil {
    return err
}

// 4. Receive response
var resp msg.LoginResponse
if err := transport.RecvMessage(conn, &resp); err != nil {
    return err
}
```

**Proxy Registration:**
```go
// Register proxy type in init()
func init() {
    RegisterProxyFactory(reflect.TypeOf(&v1.TCPProxyConfig{}), NewTCPProxy)
}

// Factory function
func NewTCPProxy(base *BaseProxy, config v1.ProxyConfigurer) Proxy {
    return &TCPProxy{
        BaseProxy: base,
        cfg:       config.(*v1.TCPProxyConfig),
    }
}
```

**Message Handling:**
```go
// Register handler
dispatcher.RegisterHandler(&msg.ReqWorkConn{}, 
    msg.AsyncHandler(c.handleReqWorkConn))

// Handler implementation
func (c *Control) handleReqWorkConn(payload any) error {
    req, ok := payload.(*msg.ReqWorkConn)
    if !ok {
        return fmt.Errorf("invalid payload type")
    }
    // Handle message...
    return nil
}
```

## Project-Specific Notes

### Architecture
- **Client** (`client/`): Exposes local services
  - `service.go`: Main orchestrator
  - `control.go`: Control connection management
  - `proxy/`: Proxy implementations
  - `visitor/`: Visitor implementations for STCP/XTCP

- **Server** (`server/`): Receives and routes traffic
  - `service.go`: Listener management
  - `controller/`: Client registration
  - `proxy/`: Server-side handlers

- **Configuration** (`pkg/config/`):
  - `v1/`: Modern TOML/YAML/JSON configs
  - `types/`: Custom types (PortsRange, BandwidthQuantity)
  - `load.go`: Config loading and parsing

- **Transport** (`pkg/transport/`): TCP, KCP, QUIC, WebSocket, TLS

### Key Constants
- Default bind port: 7000
- TLS first byte: 0x17 (for port multiplexing)
- Authentication methods: token, oidc, tokenSource

### Feature Gates
Experimental features enabled via `featureGates` config:
```toml
featureGates = { VirtualNet = true }
```

Current alpha: `VirtualNet` - IP-level routing via TUN interface

### Security Considerations
- `allowUnsafe` required for TokenSourceExec
- `strictConfigMode` rejects unknown fields (default: true)
- Authentication required between client and server
- TLS enabled by default since v0.50.0

### Common File Locations
- Entry points: `cmd/frps/main.go`, `cmd/frpc/main.go`
- Config schemas: `pkg/config/v1/client.go`, `pkg/config/v1/server.go`
- Service cores: `client/service.go`, `server/service.go`
- Example configs: `conf/frps_full_example.toml`, `conf/frpc_full_example.toml`

### E2E Test Framework
- Framework: `test/e2e/framework/`
- Suites: `test/e2e/suites.go`
- Mock servers: `test/mock/`
- Uses Ginkgo v2 and Gomega matchers
- Run with debug: `DEBUG=true LOG_LEVEL=trace ./hack/run-e2e.sh`

### Important Dependencies
- `github.com/fatedier/golib`: Shared utilities
- `github.com/hashicorp/yamux`: Connection multiplexing
- `github.com/quic-go/quic-go`: QUIC protocol
- `github.com/spf13/cobra`: CLI framework
- `github.com/onsi/ginkgo/v2`: E2E testing

### Version Notes
- v0.52.0+: TOML/YAML/JSON support (INI deprecated)
- v0.50.0+: TLS enabled by default
- v0.53.0+: SSH Tunnel Gateway
- v0.62.0+: VirtualNet (alpha)

## Before Making Changes

1. **Run existing tests**: `go test ./...` to ensure baseline
2. **Check code style**: `make fmt && make vet`
3. **Run linter**: `golangci-lint run`
4. **Add tests**: New features must include tests
5. **Update docs**: If changing behavior or adding features

## Common Pitfalls to Avoid

- Don't use `@ts-ignore` or `as any` (Go doesn't have these, but watch for type assertions)
- Don't suppress errors with empty catch blocks
- Don't delete failing tests to make them pass
- Don't commit without running `make fmt` first
- Don't use `log.Fatal` in library code
- Don't ignore context cancellation
- Don't forget to close resources (connections, files)
- Don't use global state when context is available

## Git Workflow

### Branch Naming
- Feature: `feature/description`
- Bug fix: `fix/description`
- Refactor: `refactor/description`

### Commit Messages
- Use imperative mood: "Add feature" not "Added feature"
- Keep subject < 50 chars
- Body for complex changes
- Reference issues: "Fix #123: description"

### Before Committing
```bash
make fmt
make vet
go test ./... -short
git add .
git commit -m "description"
```

## Getting Help

- CLAUDE.md: Project overview and architecture
- README.md: User documentation
- README_zh.md: Chinese documentation
- `conf/`: Example configurations
- `doc/`: Additional documentation
- GitHub issues: https://github.com/fatedier/frp/issues
