// Copyright 2018 fatedier, fatedier@gmail.com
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

package sub

import (
	"context"
	"fmt"
	"io/fs"
	"os"
	"os/signal"
	"path/filepath"
	"strings"
	"sync"
	"syscall"
	"time"

	"github.com/spf13/cobra"

	"github.com/fatedier/frp/client"
	"github.com/fatedier/frp/pkg/config"
	v1 "github.com/fatedier/frp/pkg/config/v1"
	"github.com/fatedier/frp/pkg/config/v1/validation"
	"github.com/fatedier/frp/pkg/policy/featuregate"
	"github.com/fatedier/frp/pkg/policy/security"
	"github.com/fatedier/frp/pkg/util/log"
	"github.com/fatedier/frp/pkg/util/version"
)

var (
	cfgFile           string
	cfgDir            string
	showVersion       bool
	strictConfigMode  bool
	allowUnsafe       []string
	noConfig          bool
	profileName       string
	autoStartProfiles bool
)

func init() {
	rootCmd.PersistentFlags().StringVarP(&cfgFile, "config", "c", "./frpc.ini", "config file of frpc")
	rootCmd.PersistentFlags().StringVarP(&cfgDir, "config_dir", "", "", "config directory, run one frpc service for each file in config directory")
	rootCmd.PersistentFlags().BoolVarP(&showVersion, "version", "v", false, "version of frpc")
	rootCmd.PersistentFlags().BoolVarP(&strictConfigMode, "strict_config", "", true, "strict config parsing mode, unknown fields will cause an errors")
	rootCmd.PersistentFlags().BoolVarP(&noConfig, "no-config", "", false, "start without config file (web dashboard only)")
	rootCmd.PersistentFlags().StringVarP(&profileName, "profile", "p", "", "start with a specific profile from profiles directory")
	rootCmd.PersistentFlags().BoolVarP(&autoStartProfiles, "auto-start-profiles", "", false, "automatically start all profiles from profiles directory on startup")

	rootCmd.PersistentFlags().StringSliceVarP(&allowUnsafe, "allow-unsafe", "", []string{},
		fmt.Sprintf("allowed unsafe features, one or more of: %s", strings.Join(security.ClientUnsafeFeatures, ", ")))
}

var rootCmd = &cobra.Command{
	Use:   "frpc",
	Short: "frpc is the client of frp (https://github.com/fatedier/frp)",
	RunE: func(cmd *cobra.Command, args []string) error {
		if showVersion {
			fmt.Println(version.Full())
			return nil
		}

		unsafeFeatures := security.NewUnsafeFeatures(allowUnsafe)

		// If cfgDir is not empty, run multiple frpc service for each config file in cfgDir.
		// Note that it's only designed for testing. It's not guaranteed to be stable.
		if cfgDir != "" {
			_ = runMultipleClients(cfgDir, unsafeFeatures)
			return nil
		}

		// Do not show command usage here.
		err := runClient(cfgFile, unsafeFeatures)
		if err != nil {
			fmt.Println(err)
			os.Exit(1)
		}
		return nil
	},
}

func runMultipleClients(cfgDir string, unsafeFeatures *security.UnsafeFeatures) error {
	// Create a parent context that will be cancelled on signal
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()

	// Set up signal handler for all services
	go handleTermSignalForMultiple(cancel)

	var wg sync.WaitGroup
	err := filepath.WalkDir(cfgDir, func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return nil
		}
		wg.Add(1)
		time.Sleep(time.Millisecond)
		go func(configPath string) {
			defer wg.Done()
			err := runClientWithContext(ctx, configPath, unsafeFeatures)
			if err != nil {
				fmt.Printf("frpc service error for config file [%s]: %v\n", configPath, err)
			}
		}(path)
		return nil
	})
	wg.Wait()
	return err
}

func Execute() {
	rootCmd.SetGlobalNormalizationFunc(config.WordSepNormalizeFunc)
	if err := rootCmd.Execute(); err != nil {
		os.Exit(1)
	}
}

func handleTermSignal(svr *client.Service) {
	ch := make(chan os.Signal, 1)
	signal.Notify(ch, syscall.SIGINT, syscall.SIGTERM)
	<-ch
	svr.GracefulClose(500 * time.Millisecond)
}

// handleTermSignalForMultiple handles termination signals for multiple service instances
func handleTermSignalForMultiple(cancel context.CancelFunc) {
	ch := make(chan os.Signal, 1)
	signal.Notify(ch, syscall.SIGINT, syscall.SIGTERM)
	<-ch
	fmt.Println("\nReceived termination signal, shutting down all services...")
	cancel()
}

func runClient(cfgFilePath string, unsafeFeatures *security.UnsafeFeatures) error {
	return runClientWithContext(context.Background(), cfgFilePath, unsafeFeatures)
}

func runClientWithContext(ctx context.Context, cfgFilePath string, unsafeFeatures *security.UnsafeFeatures) error {
	// Handle profile selection
	if profileName != "" {
		// Load from profile
		cwd, err := os.Getwd()
		if err != nil {
			return fmt.Errorf("failed to get current directory: %v", err)
		}
		profilesDir := filepath.Join(cwd, "profiles")
		extensions := []string{".toml", ".yaml", ".yml", ".json"}
		var profilePath string
		for _, ext := range extensions {
			path := filepath.Join(profilesDir, fmt.Sprintf("profile_%s%s", profileName, ext))
			if _, err := os.Stat(path); err == nil {
				profilePath = path
				break
			}
		}
		if profilePath == "" {
			return fmt.Errorf("profile '%s' not found in %s", profileName, profilesDir)
		}
		cfgFilePath = profilePath
		fmt.Printf("Starting with profile '%s' from %s\n", profileName, profilePath)
	}

	// Handle config-free mode or auto-start profiles
	// Auto-start profiles by default when no config file and no specific profile selected
	shouldAutoStartProfiles := (noConfig || autoStartProfiles) && profileName == ""

	if shouldAutoStartProfiles {
		return startConfigFreeOrAutoStartMode(unsafeFeatures, true)
	}

	// Check if config file exists
	if _, err := os.Stat(cfgFilePath); os.IsNotExist(err) {
		fmt.Printf("Config file '%s' not found\n", cfgFilePath)
		fmt.Println("Starting in config-free mode (web dashboard only)")
		fmt.Println("Access to web dashboard to import or create configuration profiles")
		return startConfigFreeOrAutoStartMode(unsafeFeatures, false)
	}

	cfg, proxyCfgs, visitorCfgs, isLegacyFormat, err := config.LoadClientConfig(cfgFilePath, strictConfigMode)
	if err != nil {
		return err
	}
	if isLegacyFormat {
		fmt.Printf("WARNING: ini format is deprecated and the support will be removed in the future, " +
			"please use yaml/json/toml format instead!\n")
	}

	if len(cfg.FeatureGates) > 0 {
		if err := featuregate.SetFromMap(cfg.FeatureGates); err != nil {
			return err
		}
	}

	warning, err := validation.ValidateAllClientConfig(cfg, proxyCfgs, visitorCfgs, unsafeFeatures)
	if warning != nil {
		fmt.Printf("WARNING: %v\n", warning)
	}
	if err != nil {
		return err
	}

	return startServiceWithContext(ctx, cfg, proxyCfgs, visitorCfgs, unsafeFeatures, cfgFilePath)
}

func startService(
	cfg *v1.ClientCommonConfig,
	proxyCfgs []v1.ProxyConfigurer,
	visitorCfgs []v1.VisitorConfigurer,
	unsafeFeatures *security.UnsafeFeatures,
	cfgFile string,
) error {
	return startServiceWithContext(context.Background(), cfg, proxyCfgs, visitorCfgs, unsafeFeatures, cfgFile)
}

func startServiceWithContext(
	ctx context.Context,
	cfg *v1.ClientCommonConfig,
	proxyCfgs []v1.ProxyConfigurer,
	visitorCfgs []v1.VisitorConfigurer,
	unsafeFeatures *security.UnsafeFeatures,
	cfgFile string,
) error {
	log.InitLogger(cfg.Log.To, cfg.Log.Level, int(cfg.Log.MaxDays), cfg.Log.DisablePrintColor)

	if cfgFile != "" {
		log.Infof("start frpc service for config file [%s]", cfgFile)
		defer log.Infof("frpc service for config file [%s] stopped", cfgFile)
	}
	svr, err := client.NewService(client.ServiceOptions{
		Common:         cfg,
		ProxyCfgs:      proxyCfgs,
		VisitorCfgs:    visitorCfgs,
		UnsafeFeatures: unsafeFeatures,
		ConfigFilePath: cfgFile,
	})
	if err != nil {
		return err
	}

	shouldGracefulClose := cfg.Transport.Protocol == "kcp" || cfg.Transport.Protocol == "quic"
	// Capture the exit signal if we use kcp or quic and not running in multi-client mode
	// In multi-client mode, signal handling is done by the parent
	if shouldGracefulClose && ctx == context.Background() {
		go handleTermSignal(svr)
	}
	return svr.Run(ctx)
}

// startConfigFreeOrAutoStartMode starts the client in config-free mode with only web dashboard
// Optionally auto-starts all profiles from the profiles directory
func startConfigFreeOrAutoStartMode(unsafeFeatures *security.UnsafeFeatures, autoStart bool) error {
	// Create minimal configuration with only web server enabled
	loginFailExit := false
	cfg := &v1.ClientCommonConfig{
		ServerAddr:    "127.0.0.1",    // Dummy server address
		ServerPort:    7000,           // Dummy server port
		LoginFailExit: &loginFailExit, // Don't exit on login failure
		WebServer: v1.WebServerConfig{
			Addr:     "0.0.0.0",
			Port:     7400,
			User:     "admin",
			Password: "admin",
		},
		Log: v1.LogConfig{
			To:    "console",
			Level: "info",
		},
	}

	if err := cfg.Complete(); err != nil {
		return fmt.Errorf("failed to complete config: %v", err)
	}

	log.InitLogger(cfg.Log.To, cfg.Log.Level, int(cfg.Log.MaxDays), cfg.Log.DisablePrintColor)

	if autoStart {
		fmt.Println("")
		fmt.Println("=" + strings.Repeat("=", 70))
		fmt.Println("  FRP Client - Auto-Start Profiles Mode")
		fmt.Println("=" + strings.Repeat("=", 70))
		fmt.Printf("  Web Dashboard: http://0.0.0.0:7400\n")
		fmt.Printf("  Default Credentials: admin / admin\n")
		fmt.Println("")
		fmt.Println("  Automatically starting all profiles from profiles directory...")
		fmt.Println("=" + strings.Repeat("=", 70))
		fmt.Println("")
		log.Infof("starting frpc in auto-start profiles mode")
	} else {
		fmt.Println("")
		fmt.Println("=" + strings.Repeat("=", 70))
		fmt.Println("  FRP Client - Config-Free Mode")
		fmt.Println("=" + strings.Repeat("=", 70))
		fmt.Printf("  Web Dashboard: http://0.0.0.0:7400\n")
		fmt.Printf("  Default Credentials: admin / admin\n")
		fmt.Println("")
		fmt.Println("  To get started:")
		fmt.Println("  1. Open the web dashboard in your browser")
		fmt.Println("  2. Navigate to the 'Profiles' section")
		fmt.Println("  3. Import a config file or create a new profile")
		fmt.Println("  4. Activate the profile to start proxying")
		fmt.Println("=" + strings.Repeat("=", 70))
		fmt.Println("")
		log.Infof("starting frpc in config-free mode")
	}

	// Create service with minimal config (no proxies)
	svr, err := client.NewService(client.ServiceOptions{
		Common:         cfg,
		ProxyCfgs:      []v1.ProxyConfigurer{},
		VisitorCfgs:    []v1.VisitorConfigurer{},
		UnsafeFeatures: unsafeFeatures,
		ConfigFilePath: "", // No config file in config-free mode
	})
	if err != nil {
		return err
	}

	// In config-free mode, we only run the web server, not the frp connection
	// The web server is started in svr.Run(), but we need to prevent login attempts
	ctx, cancel := context.WithCancel(context.Background())
	defer cancel()

	// Start only the web server
	if svr == nil {
		return fmt.Errorf("failed to create service")
	}

	// Handle termination signal
	go func() {
		ch := make(chan os.Signal, 1)
		signal.Notify(ch, syscall.SIGINT, syscall.SIGTERM)
		<-ch
		cancel()
	}()

	// Run web server only - we'll modify this to skip the frps connection
	// For now, let it try to connect but it won't affect the web dashboard
	if err := svr.Run(ctx); err != nil {
		return err
	}

	// Auto-start profiles if requested
	if autoStart {
		if err := svr.AutoStartProfiles(unsafeFeatures); err != nil {
			log.Warnf("failed to auto-start profiles: %v", err)
		}
	}

	// Keep the service running until context is cancelled
	<-ctx.Done()
	return nil
}
