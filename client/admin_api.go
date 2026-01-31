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
	"cmp"
	"encoding/json"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"time"

	"github.com/gorilla/mux"

	"github.com/fatedier/frp/client/proxy"
	"github.com/fatedier/frp/pkg/config"
	"github.com/fatedier/frp/pkg/config/legacy"
	"github.com/fatedier/frp/pkg/config/types"
	v1 "github.com/fatedier/frp/pkg/config/v1"
	"github.com/fatedier/frp/pkg/config/v1/validation"
	httppkg "github.com/fatedier/frp/pkg/util/http"
	"github.com/fatedier/frp/pkg/util/log"
	netpkg "github.com/fatedier/frp/pkg/util/net"
)

type GeneralResponse struct {
	Code int
	Msg  string
}

func (svr *Service) registerRouteHandlers(helper *httppkg.RouterRegisterHelper) {
	helper.Router.HandleFunc("/healthz", svr.healthz)
	subRouter := helper.Router.NewRoute().Subrouter()

	subRouter.Use(helper.AuthMiddleware.Middleware)

	// api, see admin_api.go
	subRouter.HandleFunc("/api/reload", svr.apiReload).Methods("GET")
	subRouter.HandleFunc("/api/stop", svr.apiStop).Methods("POST")
	subRouter.HandleFunc("/api/status", svr.apiStatus).Methods("GET")
	subRouter.HandleFunc("/api/config", svr.apiGetConfig).Methods("GET")
	subRouter.HandleFunc("/api/config", svr.apiPutConfig).Methods("PUT")

	// profile management
	subRouter.HandleFunc("/api/profiles", svr.apiListProfiles).Methods("GET")
	subRouter.HandleFunc("/api/profiles", svr.apiCreateProfile).Methods("POST")
	subRouter.HandleFunc("/api/profiles/batch", svr.apiBatchUploadProfiles).Methods("POST")
	subRouter.HandleFunc("/api/profiles/active", svr.apiListActiveProfiles).Methods("GET")
	subRouter.HandleFunc("/api/profiles/{name}", svr.apiGetProfile).Methods("GET")
	subRouter.HandleFunc("/api/profiles/{name}", svr.apiUpdateProfile).Methods("PUT")
	subRouter.HandleFunc("/api/profiles/{name}", svr.apiDeleteProfile).Methods("DELETE")
	subRouter.HandleFunc("/api/profiles/{name}/export", svr.apiExportProfile).Methods("GET")
	subRouter.HandleFunc("/api/profiles/{name}/activate", svr.apiActivateProfile).Methods("POST")
	subRouter.HandleFunc("/api/profiles/{name}/deactivate", svr.apiDeactivateProfile).Methods("POST")

	// view
	subRouter.Handle("/favicon.ico", http.FileServer(helper.AssetsFS)).Methods("GET")
	subRouter.PathPrefix("/static/").Handler(
		netpkg.MakeHTTPGzipHandler(http.StripPrefix("/static/", http.FileServer(helper.AssetsFS))),
	).Methods("GET")
	subRouter.HandleFunc("/", func(w http.ResponseWriter, r *http.Request) {
		http.Redirect(w, r, "/static/", http.StatusMovedPermanently)
	})
}

// /healthz
func (svr *Service) healthz(w http.ResponseWriter, _ *http.Request) {
	w.WriteHeader(200)
}

// GET /api/reload
func (svr *Service) apiReload(w http.ResponseWriter, r *http.Request) {
	res := GeneralResponse{Code: 200}
	strictConfigMode := false
	strictStr := r.URL.Query().Get("strictConfig")
	if strictStr != "" {
		strictConfigMode, _ = strconv.ParseBool(strictStr)
	}

	log.Infof("api request [/api/reload]")
	defer func() {
		log.Infof("api response [/api/reload], code [%d]", res.Code)
		w.WriteHeader(res.Code)
		if len(res.Msg) > 0 {
			_, _ = w.Write([]byte(res.Msg))
		}
	}()

	cliCfg, proxyCfgs, visitorCfgs, _, err := config.LoadClientConfig(svr.configFilePath, strictConfigMode)
	if err != nil {
		res.Code = 400
		res.Msg = err.Error()
		log.Warnf("reload frpc proxy config error: %s", res.Msg)
		return
	}
	if _, err := validation.ValidateAllClientConfig(cliCfg, proxyCfgs, visitorCfgs, svr.unsafeFeatures); err != nil {
		res.Code = 400
		res.Msg = err.Error()
		log.Warnf("reload frpc proxy config error: %s", res.Msg)
		return
	}

	if err := svr.UpdateAllConfigurer(proxyCfgs, visitorCfgs); err != nil {
		res.Code = 500
		res.Msg = err.Error()
		log.Warnf("reload frpc proxy config error: %s", res.Msg)
		return
	}

	if err := svr.UpdateCommonConfig(cliCfg); err != nil {
		res.Code = 500
		res.Msg = err.Error()
		log.Warnf("reload frpc common config error: %s", res.Msg)
		return
	}

	log.Infof("success reload conf")
}

// POST /api/stop
func (svr *Service) apiStop(w http.ResponseWriter, _ *http.Request) {
	res := GeneralResponse{Code: 200}

	log.Infof("api request [/api/stop]")
	defer func() {
		log.Infof("api response [/api/stop], code [%d]", res.Code)
		w.WriteHeader(res.Code)
		if len(res.Msg) > 0 {
			_, _ = w.Write([]byte(res.Msg))
		}
	}()

	go svr.GracefulClose(100 * time.Millisecond)
}

type StatusResp map[string][]ProxyStatusResp

type ProxyStatusResp struct {
	Name       string `json:"name"`
	Type       string `json:"type"`
	Status     string `json:"status"`
	Err        string `json:"err"`
	LocalAddr  string `json:"local_addr"`
	Plugin     string `json:"plugin"`
	RemoteAddr string `json:"remote_addr"`
}

func NewProxyStatusResp(status *proxy.WorkingStatus, serverAddr string) ProxyStatusResp {
	psr := ProxyStatusResp{
		Name:   status.Name,
		Type:   status.Type,
		Status: status.Phase,
		Err:    status.Err,
	}
	baseCfg := status.Cfg.GetBaseConfig()
	if baseCfg.LocalPort != 0 {
		psr.LocalAddr = net.JoinHostPort(baseCfg.LocalIP, strconv.Itoa(baseCfg.LocalPort))
	}
	psr.Plugin = baseCfg.Plugin.Type

	if status.Err == "" {
		psr.RemoteAddr = status.RemoteAddr
		if slices.Contains([]string{"tcp", "udp"}, status.Type) {
			psr.RemoteAddr = serverAddr + psr.RemoteAddr
		}
	}
	return psr
}

// GET /api/status
func (svr *Service) apiStatus(w http.ResponseWriter, _ *http.Request) {
	var (
		buf []byte
		res StatusResp = make(map[string][]ProxyStatusResp)
	)

	log.Infof("http request [/api/status]")
	defer func() {
		log.Infof("http response [/api/status]")
		buf, _ = json.Marshal(&res)
		_, _ = w.Write(buf)
	}()

	for _, service := range svr.listServices() {
		service.ctlMu.RLock()
		ctl := service.ctl
		service.ctlMu.RUnlock()
		if ctl == nil {
			service.cfgMu.RLock()
			proxyCfgs := service.proxyCfgs
			service.cfgMu.RUnlock()

			for _, cfg := range proxyCfgs {
				baseCfg := cfg.GetBaseConfig()
				psr := ProxyStatusResp{
					Name:   baseCfg.Name,
					Type:   baseCfg.Type,
					Status: "offline",
					Err:    "server not connected",
				}
				if baseCfg.LocalPort != 0 {
					psr.LocalAddr = net.JoinHostPort(baseCfg.LocalIP, strconv.Itoa(baseCfg.LocalPort))
				}
				psr.Plugin = baseCfg.Plugin.Type
				res[baseCfg.Type] = append(res[baseCfg.Type], psr)
			}
			continue
		}
		ps := ctl.pm.GetAllProxyStatus()
		for _, status := range ps {
			res[status.Type] = append(res[status.Type], NewProxyStatusResp(status, service.common.ServerAddr))
		}
	}

	for _, arrs := range res {
		if len(arrs) <= 1 {
			continue
		}
		slices.SortFunc(arrs, func(a, b ProxyStatusResp) int {
			return cmp.Compare(a.Name, b.Name)
		})
	}
}

// GET /api/config
func (svr *Service) apiGetConfig(w http.ResponseWriter, _ *http.Request) {
	res := GeneralResponse{Code: 200}

	log.Infof("http get request [/api/config]")
	defer func() {
		log.Infof("http get response [/api/config], code [%d]", res.Code)
		w.WriteHeader(res.Code)
		if len(res.Msg) > 0 {
			_, _ = w.Write([]byte(res.Msg))
		}
	}()

	if svr.configFilePath == "" {
		res.Msg = ""
		return
	}

	content, err := os.ReadFile(svr.configFilePath)
	if err != nil {
		res.Code = 400
		res.Msg = err.Error()
		log.Warnf("load frpc config file error: %s", res.Msg)
		return
	}
	res.Msg = string(content)
}

// PUT /api/config
func (svr *Service) apiPutConfig(w http.ResponseWriter, r *http.Request) {
	res := GeneralResponse{Code: 200}

	log.Infof("http put request [/api/config]")
	defer func() {
		log.Infof("http put response [/api/config], code [%d]", res.Code)
		w.WriteHeader(res.Code)
		if len(res.Msg) > 0 {
			_, _ = w.Write([]byte(res.Msg))
		}
	}()

	// get new config content
	r.Body = http.MaxBytesReader(w, r.Body, 1<<20) // 1MB limit
	body, err := io.ReadAll(r.Body)
	if err != nil {
		res.Code = 400
		res.Msg = fmt.Sprintf("read request body error: %v", err)
		log.Warnf("%s", res.Msg)
		return
	}

	if len(body) == 0 {
		res.Code = 400
		res.Msg = "body can't be empty"
		log.Warnf("%s", res.Msg)
		return
	}

	if svr.configFilePath == "" {
		wd, err := os.Getwd()
		if err != nil {
			res.Code = 500
			res.Msg = fmt.Sprintf("get working directory error: %v", err)
			log.Warnf("%s", res.Msg)
			return
		}
		svr.configFilePath = filepath.Join(wd, "frpc.toml")
		log.Infof("config file path not set, using default: %s", svr.configFilePath)
	}

	if err := os.WriteFile(svr.configFilePath, body, 0o600); err != nil {
		res.Code = 500
		res.Msg = fmt.Sprintf("write content to frpc config file error: %v", err)
		log.Warnf("%s", res.Msg)
		return
	}
}

// GET /api/profiles
func (svr *Service) apiListProfiles(w http.ResponseWriter, _ *http.Request) {
	w.Header().Set("Content-Type", "application/json")

	log.Infof("http request [/api/profiles]")
	defer log.Infof("http response [/api/profiles]")

	if svr.profileManager == nil {
		w.WriteHeader(http.StatusServiceUnavailable)
		_ = json.NewEncoder(w).Encode(GeneralResponse{Code: 503, Msg: "profile manager not available"})
		return
	}

	profiles, err := svr.profileManager.ListProfiles()
	if err != nil {
		w.WriteHeader(http.StatusInternalServerError)
		_ = json.NewEncoder(w).Encode(GeneralResponse{Code: 500, Msg: err.Error()})
		return
	}

	// Enhance profiles with runtime status
	for i := range profiles {
		svr.enhanceProfileStatus(&profiles[i])
	}

	w.WriteHeader(http.StatusOK)
	_ = json.NewEncoder(w).Encode(profiles)
}

// GET /api/profiles/{name}
func (svr *Service) apiGetProfile(w http.ResponseWriter, r *http.Request) {
	res := GeneralResponse{Code: 200}

	log.Infof("http get request [/api/profiles/{name}]")
	defer func() {
		log.Infof("http get response [/api/profiles/{name}], code [%d], msg_len [%d]", res.Code, len(res.Msg))
		w.WriteHeader(res.Code)
		if len(res.Msg) > 0 {
			_, _ = w.Write([]byte(res.Msg))
		}
	}()

	if svr.profileManager == nil {
		res.Code = 503
		res.Msg = "profile manager not available"
		return
	}

	vars := mux.Vars(r)
	name := vars["name"]

	log.Infof("apiGetProfile: requesting profile '%s', profilesDir: %s", name, svr.profileManager.GetProfilesDir())

	content, err := svr.profileManager.GetProfile(name)
	if err != nil {
		log.Errorf("apiGetProfile: failed to get profile '%s': %v", name, err)
		res.Code = 404
		res.Msg = err.Error()
		return
	}

	log.Infof("apiGetProfile: successfully read profile '%s', content length: %d", name, len(content))
	res.Msg = content
}

// POST /api/profiles
func (svr *Service) apiCreateProfile(w http.ResponseWriter, r *http.Request) {
	res := GeneralResponse{Code: 200}

	log.Infof("http post request [/api/profiles]")
	defer func() {
		log.Infof("http post response [/api/profiles], code [%d]", res.Code)
		w.WriteHeader(res.Code)
		if len(res.Msg) > 0 {
			_, _ = w.Write([]byte(res.Msg))
		}
	}()

	if svr.profileManager == nil {
		res.Code = 503
		res.Msg = "profile manager not available"
		return
	}

	var req struct {
		Name    string `json:"name"`
		Content string `json:"content"`
	}

	if err := json.NewDecoder(r.Body).Decode(&req); err != nil {
		res.Code = 400
		res.Msg = fmt.Sprintf("invalid request body: %v", err)
		return
	}

	if err := svr.profileManager.CreateProfile(req.Name, req.Content); err != nil {
		if errors.Is(err, ErrProfileExists) {
			res.Code = http.StatusConflict
			res.Msg = err.Error()
			return
		}
		res.Code = 400
		res.Msg = err.Error()
		return
	}

	res.Msg = "profile created successfully"
}

// PUT /api/profiles/{name}
func (svr *Service) apiUpdateProfile(w http.ResponseWriter, r *http.Request) {
	res := GeneralResponse{Code: 200}

	log.Infof("http put request [/api/profiles/{name}]")
	defer func() {
		log.Infof("http put response [/api/profiles/{name}], code [%d]", res.Code)
		w.WriteHeader(res.Code)
		if len(res.Msg) > 0 {
			_, _ = w.Write([]byte(res.Msg))
		}
	}()

	if svr.profileManager == nil {
		res.Code = 503
		res.Msg = "profile manager not available"
		return
	}

	vars := mux.Vars(r)
	name := vars["name"]

	r.Body = http.MaxBytesReader(w, r.Body, 1<<20) // 1MB limit
	body, err := io.ReadAll(r.Body)
	if err != nil {
		res.Code = 400
		res.Msg = fmt.Sprintf("read request body error: %v", err)
		log.Warnf("%s", res.Msg)
		return
	}

	if err := svr.profileManager.SaveProfile(name, string(body)); err != nil {
		res.Code = 400
		res.Msg = err.Error()
		return
	}

	res.Msg = "profile updated successfully"
}

// DELETE /api/profiles/{name}
func (svr *Service) apiDeleteProfile(w http.ResponseWriter, r *http.Request) {
	res := GeneralResponse{Code: 200}

	log.Infof("http delete request [/api/profiles/{name}]")
	defer func() {
		log.Infof("http delete response [/api/profiles/{name}], code [%d]", res.Code)
		w.WriteHeader(res.Code)
		if len(res.Msg) > 0 {
			_, _ = w.Write([]byte(res.Msg))
		}
	}()

	if svr.profileManager == nil {
		res.Code = 503
		res.Msg = "profile manager not available"
		return
	}

	vars := mux.Vars(r)
	name := vars["name"]

	// Stop the service if it's active
	svr.stopChildService(name)
	svr.profileManager.RemoveActiveProfile(name)

	if err := svr.profileManager.DeleteProfile(name); err != nil {
		res.Code = 400
		res.Msg = err.Error()
		return
	}

	res.Msg = "profile deleted successfully"
}

// GET /api/profiles/{name}/export
func (svr *Service) apiExportProfile(w http.ResponseWriter, r *http.Request) {
	log.Infof("http get request [/api/profiles/{name}/export]")

	if svr.profileManager == nil {
		w.WriteHeader(http.StatusServiceUnavailable)
		_, _ = w.Write([]byte("profile manager not available"))
		return
	}

	vars := mux.Vars(r)
	name := vars["name"]

	content, fileName, err := svr.profileManager.ExportProfile(name)
	if err != nil {
		w.WriteHeader(http.StatusNotFound)
		_, _ = w.Write([]byte(err.Error()))
		return
	}

	w.Header().Set("Content-Type", "application/octet-stream")
	w.Header().Set("Content-Disposition", fmt.Sprintf("attachment; filename=%s", fileName))
	w.WriteHeader(http.StatusOK)
	_, _ = w.Write(content)
}

// POST /api/profiles/{name}/activate
func (svr *Service) apiActivateProfile(w http.ResponseWriter, r *http.Request) {
	res := GeneralResponse{Code: 200}

	log.Infof("http post request [/api/profiles/{name}/activate]")
	defer func() {
		log.Infof("http post response [/api/profiles/{name}/activate], code [%d]", res.Code)
		w.WriteHeader(res.Code)
		if len(res.Msg) > 0 {
			_, _ = w.Write([]byte(res.Msg))
		}
	}()

	if svr.profileManager == nil {
		res.Code = 503
		res.Msg = "profile manager not available"
		return
	}

	vars := mux.Vars(r)
	name := vars["name"]

	// Get the profile content
	content, err := svr.profileManager.GetProfile(name)
	if err != nil {
		res.Code = 404
		res.Msg = err.Error()
		return
	}

	// Parse the configuration
	var cfg v1.ClientConfig
	if err := config.LoadConfigure([]byte(content), &cfg, false); err != nil {
		// Try to parse as Legacy INI
		legacyCommon, errIni := legacy.UnmarshalClientConfFromIni([]byte(content))
		if errIni != nil {
			res.Code = 400
			res.Msg = fmt.Sprintf("invalid configuration: %v", err)
			log.Warnf("activate profile failed: %s", res.Msg)
			return
		}

		// Parse proxies
		legacyProxies, legacyVisitors, errProxy := legacy.LoadAllProxyConfsFromIni(legacyCommon.User, []byte(content), legacyCommon.Start)
		if errProxy != nil {
			res.Code = 400
			res.Msg = fmt.Sprintf("invalid legacy INI configuration: %v", errProxy)
			log.Warnf("activate profile failed: %s", res.Msg)
			return
		}

		// Convert to v1
		cfg.ClientCommonConfig = *legacy.Convert_ClientCommonConf_To_v1(&legacyCommon)
		if cfg.ClientCommonConfig.Log.Level == "" {
			cfg.ClientCommonConfig.Log.Level = "info"
		}
		for _, c := range legacyProxies {
			cfg.Proxies = append(cfg.Proxies, v1.TypedProxyConfig{
				ProxyConfigurer: legacy.Convert_ProxyConf_To_v1(c),
			})
		}
		for _, c := range legacyVisitors {
			cfg.Visitors = append(cfg.Visitors, v1.TypedVisitorConfig{
				VisitorConfigurer: legacy.Convert_VisitorConf_To_v1(c),
			})
		}
	}

	if err := cfg.ClientCommonConfig.Complete(); err != nil {
		res.Code = 400
		res.Msg = fmt.Sprintf("configuration validation failed: %v", err)
		log.Warnf("activate profile failed: %s", res.Msg)
		return
	}

	proxyCfgs := make([]v1.ProxyConfigurer, 0, len(cfg.Proxies))
	for _, p := range cfg.Proxies {
		p.ProxyConfigurer.Complete(cfg.ClientCommonConfig.User)
		base := p.ProxyConfigurer.GetBaseConfig()
		mode := strings.TrimSpace(strings.ToLower(base.Transport.BandwidthLimitMode))
		if mode == "" {
			mode = types.BandwidthLimitModeClient
		}
		base.Transport.BandwidthLimitMode = mode
		proxyCfgs = append(proxyCfgs, p.ProxyConfigurer)
	}
	visitorCfgs := make([]v1.VisitorConfigurer, 0, len(cfg.Visitors))
	for _, v := range cfg.Visitors {
		v.VisitorConfigurer.Complete(&cfg.ClientCommonConfig)
		visitorCfgs = append(visitorCfgs, v.VisitorConfigurer)
	}

	if _, err := validation.ValidateAllClientConfig(&cfg.ClientCommonConfig, proxyCfgs, visitorCfgs, svr.unsafeFeatures); err != nil {
		res.Code = 400
		res.Msg = fmt.Sprintf("configuration validation failed: %v", err)
		return
	}

	// Always use child service for profiles to ensure isolation and parallel execution
	// even if connecting to the same server address.
	target, exists, err := svr.ensureChildService(name, &cfg.ClientCommonConfig)
	if err != nil {
		res.Code = 500
		res.Msg = fmt.Sprintf("failed to start child service: %v", err)
		return
	}

	// If service exists (was already running or reused), update its common config
	// This ensures that if the user changed the profile (e.g. User, Token), the service reconnects with new credentials.
	if exists {
		if err := target.UpdateCommonConfig(&cfg.ClientCommonConfig); err != nil {
			res.Code = 500
			res.Msg = fmt.Sprintf("failed to update common config: %v", err)
			return
		}
	}

	if err := target.UpdateAllConfigurer(proxyCfgs, visitorCfgs); err != nil {
		res.Code = 500
		res.Msg = fmt.Sprintf("failed to activate profile: %v", err)
		return
	}

	// Mark this profile as active
	svr.profileManager.SetActiveProfile(name)

	res.Msg = "profile activated successfully"
	log.Infof("profile '%s' activated successfully", name)
}

// POST /api/profiles/{name}/deactivate
func (svr *Service) apiDeactivateProfile(w http.ResponseWriter, r *http.Request) {
	res := GeneralResponse{Code: 200}

	log.Infof("http post request [/api/profiles/{name}/deactivate]")
	defer func() {
		log.Infof("http post response [/api/profiles/{name}/deactivate], code [%d]", res.Code)
		w.WriteHeader(res.Code)
		if len(res.Msg) > 0 {
			_, _ = w.Write([]byte(res.Msg))
		}
	}()

	if svr.profileManager == nil {
		res.Code = 503
		res.Msg = "profile manager not available"
		return
	}

	vars := mux.Vars(r)
	name := vars["name"]

	svr.stopChildService(name)
	svr.profileManager.RemoveActiveProfile(name)

	res.Msg = "profile deactivated successfully"
	log.Infof("profile '%s' deactivated successfully", name)
}

// POST /api/profiles/batch
func (svr *Service) apiBatchUploadProfiles(w http.ResponseWriter, r *http.Request) {
	w.Header().Set("Content-Type", "application/json")

	log.Infof("http post request [/api/profiles/batch]")
	defer log.Infof("http post response [/api/profiles/batch]")

	if svr.profileManager == nil {
		w.WriteHeader(http.StatusServiceUnavailable)
		_ = json.NewEncoder(w).Encode(GeneralResponse{Code: 503, Msg: "profile manager not available"})
		return
	}

	// Parse multipart form (max 32MB)
	if err := r.ParseMultipartForm(32 << 20); err != nil {
		w.WriteHeader(http.StatusBadRequest)
		_ = json.NewEncoder(w).Encode(GeneralResponse{Code: 400, Msg: fmt.Sprintf("failed to parse multipart form: %v", err)})
		return
	}

	var results []UploadResult

	// Process each uploaded file
	for _, fileHeaders := range r.MultipartForm.File {
		for _, fileHeader := range fileHeaders {
			result := UploadResult{
				Filename: fileHeader.Filename,
				Success:  false,
			}

			// Open the file
			file, err := fileHeader.Open()
			if err != nil {
				result.Message = fmt.Sprintf("failed to open file: %v", err)
				results = append(results, result)
				continue
			}

			// Read file content
			content, err := io.ReadAll(file)
			file.Close()
			if err != nil {
				result.Message = fmt.Sprintf("failed to read file: %v", err)
				results = append(results, result)
				continue
			}

			// Extract profile name from filename (remove extension)
			profileName := fileHeader.Filename
			if ext := filepath.Ext(profileName); ext != "" {
				profileName = profileName[:len(profileName)-len(ext)]
			}
			// Remove "profile_" prefix if present
			profileName = strings.TrimPrefix(profileName, "profile_")

			// Create the profile
			if err := svr.profileManager.CreateProfile(profileName, string(content)); err != nil {
				if errors.Is(err, ErrProfileExists) {
					result.Message = fmt.Sprintf("profile already exists, skipped")
				} else {
					result.Message = fmt.Sprintf("failed to create profile: %v", err)
				}
				results = append(results, result)
				continue
			}

			result.Success = true
			result.Message = "profile created successfully"
			results = append(results, result)
			log.Infof("batch upload: profile '%s' created from file '%s'", profileName, fileHeader.Filename)
		}
	}

	w.WriteHeader(http.StatusOK)
	_ = json.NewEncoder(w).Encode(map[string]interface{}{
		"results": results,
		"total":   len(results),
		"success": countSuccessful(results),
	})
}

// GET /api/profiles/active
func (svr *Service) apiListActiveProfiles(w http.ResponseWriter, _ *http.Request) {
	w.Header().Set("Content-Type", "application/json")

	log.Infof("http request [/api/profiles/active]")
	defer log.Infof("http response [/api/profiles/active]")

	if svr.profileManager == nil {
		w.WriteHeader(http.StatusServiceUnavailable)
		_ = json.NewEncoder(w).Encode(GeneralResponse{Code: 503, Msg: "profile manager not available"})
		return
	}

	type ActiveProfileInfo struct {
		Name           string `json:"name"`
		ServerAddr     string `json:"serverAddr"`
		ServerPort     int    `json:"serverPort"`
		Connected      bool   `json:"connected"`
		ProxyCount     int    `json:"proxyCount"`
		ActiveProxies  int    `json:"activeProxies"`
		ConnectionTime string `json:"connectionTime,omitempty"`
	}

	var activeProfiles []ActiveProfileInfo

	// Get all child services
	svr.childServicesMu.RLock()
	for profileName, childService := range svr.childServices {
		info := ActiveProfileInfo{
			Name: profileName,
		}

		// Get common config
		childService.cfgMu.RLock()
		info.ServerAddr = childService.common.ServerAddr
		info.ServerPort = childService.common.ServerPort
		proxyCount := len(childService.proxyCfgs)
		childService.cfgMu.RUnlock()

		info.ProxyCount = proxyCount

		// Get connection status
		childService.ctlMu.RLock()
		ctl := childService.ctl
		childService.ctlMu.RUnlock()

		if ctl != nil {
			info.Connected = true
			// Count active proxies
			ps := ctl.pm.GetAllProxyStatus()
			for _, status := range ps {
				if status.Phase == "running" {
					info.ActiveProxies++
				}
			}
		} else {
			info.Connected = false
		}

		activeProfiles = append(activeProfiles, info)
	}
	svr.childServicesMu.RUnlock()

	w.WriteHeader(http.StatusOK)
	_ = json.NewEncoder(w).Encode(activeProfiles)
}

// enhanceProfileStatus adds runtime status information to a profile
func (svr *Service) enhanceProfileStatus(profile *ProfileInfo) {
	if profile == nil {
		return
	}

	// Check if this profile has an active child service
	svr.childServicesMu.RLock()
	childService, exists := svr.childServices[profile.Name]
	svr.childServicesMu.RUnlock()

	if !exists {
		return
	}

	// Get connection status
	childService.ctlMu.RLock()
	ctl := childService.ctl
	childService.ctlMu.RUnlock()

	// Get proxy count
	childService.cfgMu.RLock()
	profile.ProxyCount = len(childService.proxyCfgs)
	childService.cfgMu.RUnlock()

	if ctl != nil {
		profile.Connected = true
		// Count active proxies
		ps := ctl.pm.GetAllProxyStatus()
		for _, status := range ps {
			if status.Phase == "running" {
				profile.ActiveProxies++
			}
		}
	} else {
		profile.Connected = false
	}
}

type UploadResult struct {
	Filename string `json:"filename"`
	Success  bool   `json:"success"`
	Message  string `json:"message"`
}

// countSuccessful counts the number of successful results
func countSuccessful(results []UploadResult) int {
	count := 0
	for _, r := range results {
		if r.Success {
			count++
		}
	}
	return count
}
