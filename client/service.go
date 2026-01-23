// Copyright 2017 fatedier, fatedier@gmail.com
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

package client

import (
	"context"
	"errors"
	"fmt"
	"net"
	"os"
	"runtime"
	"sort"
	"sync"
	"time"

	"github.com/fatedier/golib/crypto"
	"github.com/samber/lo"

	"github.com/fatedier/frp/client/proxy"
	"github.com/fatedier/frp/pkg/auth"
	"github.com/fatedier/frp/pkg/config"
	v1 "github.com/fatedier/frp/pkg/config/v1"
	"github.com/fatedier/frp/pkg/config/v1/validation"
	"github.com/fatedier/frp/pkg/msg"
	"github.com/fatedier/frp/pkg/policy/security"
	httppkg "github.com/fatedier/frp/pkg/util/http"
	"github.com/fatedier/frp/pkg/util/log"
	netpkg "github.com/fatedier/frp/pkg/util/net"
	"github.com/fatedier/frp/pkg/util/version"
	"github.com/fatedier/frp/pkg/util/wait"
	"github.com/fatedier/frp/pkg/util/xlog"
	"github.com/fatedier/frp/pkg/vnet"
)

func init() {
	crypto.DefaultSalt = "frp"
	// Disable quic-go's receive buffer warning.
	os.Setenv("QUIC_GO_DISABLE_RECEIVE_BUFFER_WARNING", "true")
	// Disable quic-go's ECN support by default. It may cause issues on certain operating systems.
	if os.Getenv("QUIC_GO_DISABLE_ECN") == "" {
		os.Setenv("QUIC_GO_DISABLE_ECN", "true")
	}
}

type cancelErr struct {
	Err error
}

func (e cancelErr) Error() string {
	return e.Err.Error()
}

// ServiceOptions contains options for creating a new client service.
type ServiceOptions struct {
	Common      *v1.ClientCommonConfig
	ProxyCfgs   []v1.ProxyConfigurer
	VisitorCfgs []v1.VisitorConfigurer

	UnsafeFeatures *security.UnsafeFeatures

	// ConfigFilePath is the path to the configuration file used to initialize.
	// If it is empty, it means that the configuration file is not used for initialization.
	// It may be initialized using command line parameters or called directly.
	ConfigFilePath string

	// ClientSpec is the client specification that control the client behavior.
	ClientSpec *msg.ClientSpec

	// ConnectorCreator is a function that creates a new connector to make connections to the server.
	// The Connector shields the underlying connection details, whether it is through TCP or QUIC connection,
	// and regardless of whether multiplexing is used.
	//
	// If it is not set, the default frpc connector will be used.
	// By using a custom Connector, it can be used to implement a VirtualClient, which connects to frps
	// through a pipe instead of a real physical connection.
	ConnectorCreator func(context.Context, *v1.ClientCommonConfig) Connector

	// HandleWorkConnCb is a callback function that is called when a new work connection is created.
	//
	// If it is not set, the default frpc implementation will be used.
	HandleWorkConnCb func(*v1.ProxyBaseConfig, net.Conn, *msg.StartWorkConn) bool
}

// setServiceOptionsDefault sets the default values for ServiceOptions.
func setServiceOptionsDefault(options *ServiceOptions) error {
	if options.Common != nil {
		if err := options.Common.Complete(); err != nil {
			return err
		}
	}
	if options.ConnectorCreator == nil {
		options.ConnectorCreator = NewConnector
	}
	return nil
}

// Service is the client service that connects to frps and provides proxy services.
type Service struct {
	ctlMu sync.RWMutex
	// manager control connection with server
	ctl *Control
	// Uniq id got from frps, it will be attached to loginMsg.
	runID string

	// Auth runtime and encryption materials
	auth *auth.ClientAuth

	// web server for admin UI and apis
	webServer *httppkg.Server

	vnetController *vnet.Controller

	cfgMu       sync.RWMutex
	common      *v1.ClientCommonConfig
	proxyCfgs   []v1.ProxyConfigurer
	visitorCfgs []v1.VisitorConfigurer
	clientSpec  *msg.ClientSpec

	unsafeFeatures *security.UnsafeFeatures

	// The configuration file used to initialize this client, or an empty
	// string if no configuration file was used.
	configFilePath string

	// profile manager for managing multiple configuration profiles
	profileManager *ProfileManager

	childServicesMu sync.RWMutex
	childServices   map[string]*Service

	// service context
	ctx context.Context
	// call cancel to stop service
	cancel                   context.CancelCauseFunc
	gracefulShutdownDuration time.Duration

	// loginSignal is used to trigger login when manual start is enabled
	loginSignal chan struct{}

	connectorCreator func(context.Context, *v1.ClientCommonConfig) Connector
	handleWorkConnCb func(*v1.ProxyBaseConfig, net.Conn, *msg.StartWorkConn) bool
}

func NewService(options ServiceOptions) (*Service, error) {
	if err := setServiceOptionsDefault(&options); err != nil {
		return nil, err
	}

	var webServer *httppkg.Server
	if options.Common.WebServer.Port > 0 {
		ws, err := httppkg.NewServer(options.Common.WebServer)
		if err != nil {
			return nil, err
		}
		webServer = ws
	}

	authRuntime, err := auth.BuildClientAuth(&options.Common.Auth)
	if err != nil {
		return nil, err
	}

	// Initialize profile manager
	profileManager, err := NewProfileManager(options.ConfigFilePath)
	if err != nil {
		log.Warnf("failed to initialize profile manager: %v", err)
		// Continue without profile manager - it's not critical
	}

	s := &Service{
		ctx:              context.Background(),
		auth:             authRuntime,
		webServer:        webServer,
		common:           options.Common,
		configFilePath:   options.ConfigFilePath,
		profileManager:   profileManager,
		unsafeFeatures:   options.UnsafeFeatures,
		proxyCfgs:        options.ProxyCfgs,
		visitorCfgs:      options.VisitorCfgs,
		clientSpec:       options.ClientSpec,
		connectorCreator: options.ConnectorCreator,
		handleWorkConnCb: options.HandleWorkConnCb,
		loginSignal:      make(chan struct{}, 1),
		childServices:    make(map[string]*Service),
	}
	if webServer != nil {
		webServer.RouteRegister(s.registerRouteHandlers)
	}
	if options.Common.VirtualNet.Address != "" {
		s.vnetController = vnet.NewController(options.Common.VirtualNet)
	}
	return s, nil
}

func (svr *Service) Run(ctx context.Context) error {
	ctx, cancel := context.WithCancelCause(ctx)
	svr.ctx = xlog.NewContext(ctx, xlog.FromContextSafe(ctx))
	svr.cancel = cancel

	// set custom DNSServer
	if svr.common.DNSServer != "" {
		netpkg.SetDefaultDNSAddress(svr.common.DNSServer)
	}

	if svr.vnetController != nil {
		go func() {
			defer func() {
				if r := recover(); r != nil {
					log.Errorf("virtual network controller panic recovered: %v", r)
				}
			}()
			log.Infof("virtual network controller start...")
			if err := svr.vnetController.Run(); err != nil {
				log.Warnf("virtual network controller exit with error: %v", err)
			}
		}()
	}

	if svr.webServer != nil {
		go func() {
			defer func() {
				if r := recover(); r != nil {
					log.Errorf("admin server panic recovered: %v", r)
				}
			}()
			log.Infof("admin server listen on %s", svr.webServer.Address())
			if err := svr.webServer.Run(); err != nil {
				log.Warnf("admin server exit with error: %v", err)
			}
		}()
	}

	// Auto-start profiles for the root service (non-embedded)
	if svr.configFilePath != "embedded" {
		go func() {
			defer func() {
				if r := recover(); r != nil {
					log.Errorf("auto-start profiles panic recovered: %v", r)
				}
			}()
			time.Sleep(100 * time.Millisecond)
			_ = svr.AutoStartProfiles(svr.unsafeFeatures)
		}()
	}

	// If configFilePath is empty (config-free mode), wait for manual start signal
	if svr.configFilePath == "" {
		log.Infof("No config file path, waiting for configuration update to start connection...")
		select {
		case <-svr.loginSignal:
			log.Infof("Configuration received, starting connection...")
		case <-svr.ctx.Done():
			svr.stop()
			return nil
		}
	}

	// first login to frps
	svr.loopLoginUntilSuccess(10*time.Second, lo.FromPtr(svr.common.LoginFailExit))
	if svr.ctl == nil {
		cancelCause := cancelErr{}
		_ = errors.As(context.Cause(svr.ctx), &cancelCause)
		return fmt.Errorf("login to the server failed: %v. With loginFailExit enabled, no additional retries will be attempted", cancelCause.Err)
	}

	go svr.keepControllerWorking()

	<-svr.ctx.Done()
	svr.stop()
	return nil
}

func (svr *Service) keepControllerWorking() {
	<-svr.ctl.Done()

	// There is a situation where the login is successful but due to certain reasons,
	// the control immediately exits. It is necessary to limit the frequency of reconnection in this case.
	// The interval for the first three retries in 1 minute will be very short, and then it will increase exponentially.
	// The maximum interval is 20 seconds.
	wait.BackoffUntil(func() (bool, error) {
		// loopLoginUntilSuccess is another layer of loop that will continuously attempt to
		// login to server until successful.
		svr.loopLoginUntilSuccess(20*time.Second, false)
		svr.ctlMu.RLock()
		if svr.ctl != nil {
			svr.ctlMu.RUnlock()
			<-svr.ctl.Done()
			return false, errors.New("control is closed and try another loop")
		}
		svr.ctlMu.RUnlock()
		// If control is nil, it means that login failed and service is also closed.
		return false, nil
	}, wait.NewFastBackoffManager(
		wait.FastBackoffOptions{
			Duration:        time.Second,
			Factor:          2,
			Jitter:          0.1,
			MaxDuration:     20 * time.Second,
			FastRetryCount:  3,
			FastRetryDelay:  200 * time.Millisecond,
			FastRetryWindow: time.Minute,
			FastRetryJitter: 0.5,
		},
	), true, svr.ctx.Done())
}

// login creates a connection to frps and registers it self as a client
// conn: control connection
// session: if it's not nil, using tcp mux
func (svr *Service) login() (conn net.Conn, connector Connector, err error) {
	xl := xlog.FromContextSafe(svr.ctx)
	connector = svr.connectorCreator(svr.ctx, svr.common)
	if err = connector.Open(); err != nil {
		return nil, nil, err
	}

	defer func() {
		if err != nil {
			connector.Close()
		}
	}()

	conn, err = connector.Connect()
	if err != nil {
		return
	}

	loginMsg := &msg.Login{
		Arch:      runtime.GOARCH,
		Os:        runtime.GOOS,
		PoolCount: svr.common.Transport.PoolCount,
		User:      svr.common.User,
		Version:   version.Full(),
		Timestamp: time.Now().Unix(),
		RunID:     svr.runID,
		Metas:     svr.common.Metadatas,
	}
	if svr.clientSpec != nil {
		loginMsg.ClientSpec = *svr.clientSpec
	}

	// Add auth
	if err = svr.auth.Setter.SetLogin(loginMsg); err != nil {
		return
	}

	if err = msg.WriteMsg(conn, loginMsg); err != nil {
		return
	}

	var loginRespMsg msg.LoginResp
	_ = conn.SetReadDeadline(time.Now().Add(10 * time.Second))
	if err = msg.ReadMsgInto(conn, &loginRespMsg); err != nil {
		return
	}
	_ = conn.SetReadDeadline(time.Time{})

	if loginRespMsg.Error != "" {
		err = fmt.Errorf("%s", loginRespMsg.Error)
		xl.Errorf("%s", loginRespMsg.Error)
		return
	}

	svr.runID = loginRespMsg.RunID
	xl.AddPrefix(xlog.LogPrefix{Name: "runID", Value: svr.runID})

	xl.Infof("login to server success, get run id [%s]", loginRespMsg.RunID)
	return
}

func (svr *Service) loopLoginUntilSuccess(maxInterval time.Duration, firstLoginExit bool) {
	xl := xlog.FromContextSafe(svr.ctx)

	loginFunc := func() (bool, error) {
		xl.Infof("try to connect to server...")
		conn, connector, err := svr.login()
		if err != nil {
			xl.Warnf("connect to server error: %v", err)
			if firstLoginExit {
				svr.cancel(cancelErr{Err: err})
			}
			return false, err
		}

		svr.cfgMu.RLock()
		proxyCfgs := svr.proxyCfgs
		visitorCfgs := svr.visitorCfgs
		svr.cfgMu.RUnlock()

		connEncrypted := svr.clientSpec == nil || svr.clientSpec.Type != "ssh-tunnel"

		sessionCtx := &SessionContext{
			Common:         svr.common,
			RunID:          svr.runID,
			Conn:           conn,
			ConnEncrypted:  connEncrypted,
			Auth:           svr.auth,
			Connector:      connector,
			VnetController: svr.vnetController,
		}
		ctl, err := NewControl(svr.ctx, sessionCtx)
		if err != nil {
			conn.Close()
			xl.Errorf("new control error: %v", err)
			return false, err
		}
		ctl.SetInWorkConnCallback(svr.handleWorkConnCb)

		ctl.Run(proxyCfgs, visitorCfgs)
		// close and replace previous control
		svr.ctlMu.Lock()
		if svr.ctl != nil {
			svr.ctl.Close()
		}
		svr.ctl = ctl
		svr.ctlMu.Unlock()
		return true, nil
	}

	// try to reconnect to server until success
	wait.BackoffUntil(loginFunc, wait.NewFastBackoffManager(
		wait.FastBackoffOptions{
			Duration:    time.Second,
			Factor:      2,
			Jitter:      0.1,
			MaxDuration: maxInterval,
		}), true, svr.ctx.Done())
}

func (svr *Service) UpdateAllConfigurer(proxyCfgs []v1.ProxyConfigurer, visitorCfgs []v1.VisitorConfigurer) error {
	svr.cfgMu.Lock()
	svr.proxyCfgs = proxyCfgs
	svr.visitorCfgs = visitorCfgs
	svr.cfgMu.Unlock()

	svr.ctlMu.RLock()
	ctl := svr.ctl
	svr.ctlMu.RUnlock()

	if ctl != nil {
		return svr.ctl.UpdateAllConfigurer(proxyCfgs, visitorCfgs)
	}
	return nil
}

func (svr *Service) UpdateCommonConfig(cfg *v1.ClientCommonConfig) error {
	svr.cfgMu.Lock()
	svr.common = cfg
	// Rebuild auth runtime if needed
	authRuntime, err := auth.BuildClientAuth(&cfg.Auth)
	if err == nil {
		svr.auth = authRuntime
	}
	svr.cfgMu.Unlock()

	if err != nil {
		return fmt.Errorf("failed to rebuild auth: %v", err)
	}

	// Trigger login if waiting
	select {
	case svr.loginSignal <- struct{}{}:
	default:
		// Already running, force reconnect by closing current control
		svr.ctlMu.Lock()
		ctl := svr.ctl
		if ctl != nil {
			ctl.Close()
		}
		svr.ctlMu.Unlock()
	}
	return nil
}

func (svr *Service) Close() {
	svr.GracefulClose(time.Duration(0))
}

func (svr *Service) GracefulClose(d time.Duration) {
	svr.gracefulShutdownDuration = d
	svr.cancel(nil)
}

func (svr *Service) stop() {
	svr.ctlMu.Lock()
	defer svr.ctlMu.Unlock()
	if svr.ctl != nil {
		svr.ctl.GracefulClose(svr.gracefulShutdownDuration)
		svr.ctl = nil
	}
	if svr.webServer != nil {
		svr.webServer.Close()
		svr.webServer = nil
	}
	svr.childServicesMu.Lock()
	for _, child := range svr.childServices {
		child.GracefulClose(svr.gracefulShutdownDuration)
	}
	svr.childServices = make(map[string]*Service)
	svr.childServicesMu.Unlock()
}

func (svr *Service) getProxyStatus(name string) (*proxy.WorkingStatus, bool) {
	svr.ctlMu.RLock()
	ctl := svr.ctl
	svr.ctlMu.RUnlock()

	if ctl == nil {
		return nil, false
	}
	return ctl.pm.GetProxyStatus(name)
}

func (svr *Service) StatusExporter() StatusExporter {
	return &statusExporterImpl{
		getProxyStatusFunc: svr.getProxyStatus,
	}
}

func (svr *Service) serverKey(common *v1.ClientCommonConfig) string {
	return fmt.Sprintf("%s:%d", common.ServerAddr, common.ServerPort)
}

func (svr *Service) listServices() []*Service {
	services := []*Service{svr}
	svr.childServicesMu.RLock()
	for _, child := range svr.childServices {
		services = append(services, child)
	}
	svr.childServicesMu.RUnlock()
	return services
}

func (svr *Service) ensureChildService(profileName string, common *v1.ClientCommonConfig) (*Service, bool, error) {
	key := profileName
	svr.childServicesMu.RLock()
	if child, ok := svr.childServices[key]; ok {
		svr.childServicesMu.RUnlock()
		return child, true, nil
	}
	svr.childServicesMu.RUnlock()

	cfgCopy := *common
	cfgCopy.WebServer = v1.WebServerConfig{}

	child, err := NewService(ServiceOptions{
		Common:         &cfgCopy,
		ProxyCfgs:      []v1.ProxyConfigurer{},
		VisitorCfgs:    []v1.VisitorConfigurer{},
		UnsafeFeatures: svr.unsafeFeatures,
		ConfigFilePath: "embedded",
	})
	if err != nil {
		return nil, false, err
	}

	svr.childServicesMu.Lock()
	if existing, ok := svr.childServices[key]; ok {
		svr.childServicesMu.Unlock()
		child.Close()
		return existing, true, nil
	}
	if svr.childServices == nil {
		svr.childServices = make(map[string]*Service)
	}
	svr.childServices[key] = child
	svr.childServicesMu.Unlock()

	go func() {
		if err := child.Run(context.Background()); err != nil {
			log.Warnf("child service for %s exited: %v", key, err)
		}
	}()
	return child, false, nil
}

func (svr *Service) stopChildService(profileName string) {
	svr.childServicesMu.Lock()
	if child, ok := svr.childServices[profileName]; ok {
		child.Close()
		delete(svr.childServices, profileName)
	}
	svr.childServicesMu.Unlock()
}

type StatusExporter interface {
	GetProxyStatus(name string) (*proxy.WorkingStatus, bool)
}

type statusExporterImpl struct {
	getProxyStatusFunc func(name string) (*proxy.WorkingStatus, bool)
}

func (s *statusExporterImpl) GetProxyStatus(name string) (*proxy.WorkingStatus, bool) {
	return s.getProxyStatusFunc(name)
}

// AutoStartProfiles automatically loads and starts all profiles from the profiles directory
func (svr *Service) AutoStartProfiles(unsafeFeatures *security.UnsafeFeatures) error {
	if svr.profileManager == nil {
		return fmt.Errorf("profile manager not available")
	}

	profiles, err := svr.profileManager.ListProfiles()
	if err != nil {
		return fmt.Errorf("failed to list profiles: %v", err)
	}

	activeProfileNames := svr.profileManager.GetActiveProfiles()
	if len(activeProfileNames) == 0 && len(profiles) > 0 {
		// If no state file or no active profiles, default to starting all existing ones
		for _, p := range profiles {
			activeProfileNames = append(activeProfileNames, p.Name)
		}
	}

	if len(activeProfileNames) == 0 {
		log.Infof("No active profiles to start")
		return nil
	}

	// Filter and sort for deterministic loading order
	sort.Strings(activeProfileNames)

	log.Infof("Found %d profile(s) to auto-start: %v", len(activeProfileNames), activeProfileNames)

	var wg sync.WaitGroup
	var mu sync.Mutex
	var successCount int
	var errorCount int

	for _, name := range activeProfileNames {
		wg.Add(1)
		go func(pName string) {
			defer wg.Done()

			profilePath := svr.profileManager.GetProfilePath(pName)
			cliCfg, proxyCfgs, visitorCfgs, isLegacyFormat, err := config.LoadClientConfig(profilePath, false)
			if err != nil {
				mu.Lock()
				errorCount++
				mu.Unlock()
				log.Warnf("failed to parse profile '%s': %v", pName, err)
				return
			}

			if isLegacyFormat {
				log.Infof("profile '%s' is using legacy INI format", pName)
			}

			if _, err := validation.ValidateAllClientConfig(cliCfg, proxyCfgs, visitorCfgs, unsafeFeatures); err != nil {
				mu.Lock()
				errorCount++
				mu.Unlock()
				log.Warnf("failed to validate profile '%s': %v", pName, err)
				return
			}

			child, exists, err := svr.ensureChildService(pName, cliCfg)
			if err != nil {
				mu.Lock()
				errorCount++
				mu.Unlock()
				log.Warnf("failed to start child service for profile '%s': %v", pName, err)
				return
			}

			if exists {
				if err := child.UpdateCommonConfig(cliCfg); err != nil {
					mu.Lock()
					errorCount++
					mu.Unlock()
					log.Warnf("failed to update config for profile '%s': %v", pName, err)
					return
				}
			}

			if err := child.UpdateAllConfigurer(proxyCfgs, visitorCfgs); err != nil {
				mu.Lock()
				errorCount++
				mu.Unlock()
				log.Warnf("failed to activate profile '%s': %v", pName, err)
				return
			}

			svr.profileManager.SetActiveProfile(pName)
			mu.Lock()
			successCount++
			mu.Unlock()
			log.Infof("successfully started profile '%s'", pName)
		}(name)
	}

	wg.Wait()

	if errorCount > 0 {
		log.Warnf("auto-start completed: %d success, %d failed", successCount, errorCount)
	} else {
		log.Infof("auto-start completed: all %d profile(s) started successfully", successCount)
	}

	return nil
}
