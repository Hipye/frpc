// Copyright 2024 fatedier, fatedier@gmail.com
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
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"time"

	"gopkg.in/yaml.v3"

	"github.com/fatedier/frp/pkg/config"
	"github.com/fatedier/frp/pkg/config/legacy"
	v1 "github.com/fatedier/frp/pkg/config/v1"
	"github.com/fatedier/frp/pkg/util/log"
)

// ProfileInfo contains metadata about a configuration profile
type ProfileInfo struct {
	Name          string    `json:"name"`
	ServerAddr    string    `json:"serverAddr"`
	ServerPort    int       `json:"serverPort"`
	LastModified  time.Time `json:"lastModified"`
	IsActive      bool      `json:"isActive"`
	Connected     bool      `json:"connected,omitempty"`
	ProxyCount    int       `json:"proxyCount,omitempty"`
	ActiveProxies int       `json:"activeProxies,omitempty"`
	FilePath      string    `json:"filePath"`
}

// ProfileManager manages configuration profiles
type ProfileManager struct {
	profilesDir        string
	activeProfileName  string
	activeProfileNames map[string]struct{}
	stateFile          string
}

var ErrProfileExists = errors.New("profile already exists")

// NewProfileManager creates a new profile manager
func NewProfileManager(configFilePath string) (*ProfileManager, error) {
	var profilesDir string

	if configFilePath != "" {
		// Profiles directory is relative to the config file
		configDir := filepath.Dir(configFilePath)
		profilesDir = filepath.Join(configDir, "profiles")
	} else {
		// If no config file, use current directory
		cwd, err := os.Getwd()
		if err != nil {
			return nil, fmt.Errorf("failed to get current directory: %v", err)
		}
		profilesDir = filepath.Join(cwd, "profiles")
	}

	// Create profiles directory if it doesn't exist
	if err := os.MkdirAll(profilesDir, 0755); err != nil {
		return nil, fmt.Errorf("failed to create profiles directory: %v", err)
	}

	pm := &ProfileManager{
		profilesDir: profilesDir,
		stateFile:   filepath.Join(profilesDir, ".state"),
	}

	if err := pm.loadActiveState(); err != nil {
		log.Warnf("failed to load active profiles state: %v", err)
	}

	return pm, nil
}

// GetProfilesDir returns the profiles directory path
func (pm *ProfileManager) GetProfilesDir() string {
	return pm.profilesDir
}

// SetActiveProfile sets the currently active profile name and saves state
func (pm *ProfileManager) SetActiveProfile(name string) {
	if pm.activeProfileNames == nil {
		pm.activeProfileNames = make(map[string]struct{})
	}
	pm.activeProfileName = name
	pm.activeProfileNames[name] = struct{}{}

	if err := pm.saveActiveState(); err != nil {
		log.Warnf("failed to save active profiles state: %v", err)
	}
}

// RemoveActiveProfile removes a profile from active state and saves state
func (pm *ProfileManager) RemoveActiveProfile(name string) {
	if pm.activeProfileNames == nil {
		return
	}
	delete(pm.activeProfileNames, name)
	if pm.activeProfileName == name {
		pm.activeProfileName = ""
		// Pick another one if available
		for n := range pm.activeProfileNames {
			pm.activeProfileName = n
			break
		}
	}

	if err := pm.saveActiveState(); err != nil {
		log.Warnf("failed to save active profiles state: %v", err)
	}
}

// GetActiveProfile returns the currently active profile name
func (pm *ProfileManager) GetActiveProfile() string {
	return pm.activeProfileName
}

func (pm *ProfileManager) IsActiveProfile(name string) bool {
	if pm.activeProfileNames == nil {
		return name == pm.activeProfileName
	}
	_, ok := pm.activeProfileNames[name]
	return ok
}

// ListProfiles returns a list of all available profiles
func (pm *ProfileManager) ListProfiles() ([]ProfileInfo, error) {
	entries, err := os.ReadDir(pm.profilesDir)
	if err != nil {
		return nil, fmt.Errorf("failed to read profiles directory: %v", err)
	}

	var profiles []ProfileInfo
	for _, entry := range entries {
		if entry.IsDir() {
			continue
		}

		name := entry.Name()
		if strings.HasPrefix(name, ".") {
			continue
		}
		// Only include config files (toml, yaml, yml, json, ini)
		ext := strings.ToLower(filepath.Ext(name))
		if ext != ".toml" && ext != ".yaml" && ext != ".yml" && ext != ".json" && ext != ".ini" {
			continue
		}

		// Remove "profile_" prefix and extension to get profile name
		profileName := strings.TrimPrefix(name, "profile_")
		profileName = strings.TrimSuffix(profileName, ext)

		filePath := filepath.Join(pm.profilesDir, name)
		info, err := pm.getProfileInfo(profileName, filePath)
		if err != nil {
			// Skip invalid profiles
			continue
		}

		profiles = append(profiles, info)
	}

	return profiles, nil
}

// getProfileInfo extracts profile information from a config file
func (pm *ProfileManager) getProfileInfo(name, filePath string) (ProfileInfo, error) {
	stat, err := os.Stat(filePath)
	if err != nil {
		return ProfileInfo{}, err
	}

	// Try to parse the config to extract server info
	content, err := os.ReadFile(filePath)
	if err != nil {
		return ProfileInfo{}, err
	}

	var cfg v1.ClientConfig
	// Try to parse using frp's config loader (supports TOML, YAML, JSON)
	if err := config.LoadConfigure(content, &cfg, false); err == nil {
		// Modern format parsed successfully
		return ProfileInfo{
			Name:         name,
			ServerAddr:   cfg.ClientCommonConfig.ServerAddr,
			ServerPort:   cfg.ClientCommonConfig.ServerPort,
			LastModified: stat.ModTime(),
			IsActive:     pm.IsActiveProfile(name),
			FilePath:     filePath,
		}, nil
	}

	// If modern format parsing failed or returned empty values, try INI format
	if cfg.ClientCommonConfig.ServerAddr == "" && cfg.ClientCommonConfig.ServerPort == 0 {
		legacyCommon, errIni := legacy.UnmarshalClientConfFromIni(content)
		if errIni != nil {
			// INI parsing also failed
			return ProfileInfo{}, fmt.Errorf("failed to parse config as TOML/YAML/JSON and INI format")
		}

		// Convert legacy INI to v1 format
		convertedConfig := *legacy.Convert_ClientCommonConf_To_v1(&legacyCommon)

		return ProfileInfo{
			Name:         name,
			ServerAddr:   convertedConfig.ServerAddr,
			ServerPort:   convertedConfig.ServerPort,
			LastModified: stat.ModTime(),
			IsActive:     pm.IsActiveProfile(name),
			FilePath:     filePath,
		}, nil
	}

	// If modern format parsed but values are empty, return the profile anyway
	return ProfileInfo{
		Name:         name,
		ServerAddr:   cfg.ClientCommonConfig.ServerAddr,
		ServerPort:   cfg.ClientCommonConfig.ServerPort,
		LastModified: stat.ModTime(),
		IsActive:     pm.IsActiveProfile(name),
		FilePath:     filePath,
	}, nil
}

// GetProfile reads a specific profile's configuration
func (pm *ProfileManager) GetProfile(name string) (string, error) {
	filePath := pm.getProfilePath(name)

	content, err := os.ReadFile(filePath)
	if err != nil {
		if os.IsNotExist(err) {
			return "", fmt.Errorf("profile '%s' not found", name)
		}
		return "", fmt.Errorf("failed to read profile: %v", err)
	}

	return string(content), nil
}

// GetProfilePath returns the actual file path for a profile name
func (pm *ProfileManager) GetProfilePath(name string) string {
	return pm.getProfilePath(name)
}

func (pm *ProfileManager) CreateProfile(name, content string) error {
	if name == "" {
		return fmt.Errorf("profile name cannot be empty")
	}
	if pm.profileExists(name) {
		return fmt.Errorf("%w: %s", ErrProfileExists, name)
	}
	return pm.SaveProfile(name, content)
}

// SaveProfile saves or updates a profile
func (pm *ProfileManager) SaveProfile(name, content string) error {
	if name == "" {
		return fmt.Errorf("profile name cannot be empty")
	}

	// Validate the configuration before saving
	if err := pm.validateConfig([]byte(content)); err != nil {
		return fmt.Errorf("invalid configuration: %v", err)
	}

	// Determine file extension based on content format
	ext := pm.detectConfigFormat([]byte(content))
	fileName := fmt.Sprintf("profile_%s%s", name, ext)
	filePath := filepath.Join(pm.profilesDir, fileName)

	// Write the file
	if err := os.WriteFile(filePath, []byte(content), 0600); err != nil {
		return fmt.Errorf("failed to save profile: %v", err)
	}

	return nil
}

// DeleteProfile deletes a profile
func (pm *ProfileManager) DeleteProfile(name string) error {
	if name == "" {
		return fmt.Errorf("profile name cannot be empty")
	}

	filePath := pm.getProfilePath(name)

	if err := os.Remove(filePath); err != nil {
		if os.IsNotExist(err) {
			return fmt.Errorf("profile '%s' not found", name)
		}
		return fmt.Errorf("failed to delete profile: %v", err)
	}

	// Ensure it's removed from active state if it was there
	pm.RemoveActiveProfile(name)

	return nil
}

// ExportProfile returns the profile content for download
func (pm *ProfileManager) ExportProfile(name string) ([]byte, string, error) {
	filePath := pm.getProfilePath(name)

	content, err := os.ReadFile(filePath)
	if err != nil {
		if os.IsNotExist(err) {
			return nil, "", fmt.Errorf("profile '%s' not found", name)
		}
		return nil, "", fmt.Errorf("failed to read profile: %v", err)
	}

	fileName := filepath.Base(filePath)
	return content, fileName, nil
}

// getProfilePath finds the actual file path for a profile name
func (pm *ProfileManager) getProfilePath(name string) string {
	// Try different extensions
	extensions := []string{".toml", ".yaml", ".yml", ".json", ".ini"}
	for _, ext := range extensions {
		fileName := fmt.Sprintf("profile_%s%s", name, ext)
		filePath := filepath.Join(pm.profilesDir, fileName)
		if _, err := os.Stat(filePath); err == nil {
			return filePath
		}
	}

	// Default to .toml if not found
	return filepath.Join(pm.profilesDir, fmt.Sprintf("profile_%s.toml", name))
}

func (pm *ProfileManager) profileExists(name string) bool {
	extensions := []string{".toml", ".yaml", ".yml", ".json", ".ini"}
	for _, ext := range extensions {
		fileName := fmt.Sprintf("profile_%s%s", name, ext)
		filePath := filepath.Join(pm.profilesDir, fileName)
		if _, err := os.Stat(filePath); err == nil {
			return true
		}
	}
	return false
}

// validateConfig validates a configuration string
func (pm *ProfileManager) validateConfig(content []byte) error {
	log.Infof("Validating config content (len=%d)", len(content))

	// Try to parse the configuration as v1
	var cfg v1.ClientConfig
	if err := config.LoadConfigure(content, &cfg, false); err != nil {
		log.Warnf("v1 config parsing failed: %v", err)

		// If v1 parsing fails, try to parse as legacy INI
		legacyCommon, errIni := legacy.UnmarshalClientConfFromIni(content)
		if errIni == nil {
			log.Infof("Legacy INI common section parsed successfully")
			// Legacy INI common section parsed successfully, now check proxies
			if _, _, errProxy := legacy.LoadAllProxyConfsFromIni(legacyCommon.User, content, legacyCommon.Start); errProxy == nil {
				log.Infof("Legacy INI proxies parsed successfully")
				return nil
			} else {
				log.Warnf("Legacy INI proxies parsing failed: %v", errProxy)
			}
		} else {
			log.Warnf("Legacy INI common parsing failed: %v", errIni)
		}

		// Provide a more user-friendly error message for JSON array input
		if strings.Contains(err.Error(), "cannot unmarshal array into Go value of type") {
			return fmt.Errorf("configuration must be a valid TOML table or JSON object, not an array. If you are trying to add multiple proxies, use [[proxies]] syntax. (Debug: v1 error: %v, INI error: %v)", err, errIni)
		}
		return err
	}
	log.Infof("Successfully parsed as v1 config")
	return nil
}

// detectConfigFormat detects the format of a configuration file
func (pm *ProfileManager) detectConfigFormat(content []byte) string {
	// Try to parse as JSON
	var jsonTest map[string]interface{}
	if err := json.Unmarshal(content, &jsonTest); err == nil {
		return ".json"
	}

	// Try to parse as YAML
	var yamlTest map[string]interface{}
	if err := yaml.Unmarshal(content, &yamlTest); err == nil {
		// Check if it looks more like TOML (has = signs)
		if strings.Contains(string(content), " = ") {
			return ".toml"
		}
		return ".yaml"
	}

	// Default to TOML
	return ".toml"
}

// loadActiveState loads active profiles state from file
func (pm *ProfileManager) loadActiveState() error {
	content, err := os.ReadFile(pm.stateFile)
	if err != nil {
		if !os.IsNotExist(err) {
			return err
		}
		return nil
	}

	var state map[string]bool
	if err := json.Unmarshal(content, &state); err != nil {
		return err
	}

	pm.activeProfileNames = make(map[string]struct{})
	for name, active := range state {
		if active {
			pm.activeProfileNames[name] = struct{}{}
		}
	}
	if len(pm.activeProfileNames) == 1 {
		for n := range pm.activeProfileNames {
			pm.activeProfileName = n
			break
		}
	}

	return nil
}

// saveActiveState saves active profiles state to file
func (pm *ProfileManager) saveActiveState() error {
	state := make(map[string]bool)
	for name := range pm.activeProfileNames {
		state[name] = true
	}

	content, err := json.MarshalIndent(state, "", "  ")
	if err != nil {
		return err
	}

	return os.WriteFile(pm.stateFile, content, 0644)
}

// GetActiveProfiles returns list of active profile names
func (pm *ProfileManager) GetActiveProfiles() []string {
	var names []string
	for name := range pm.activeProfileNames {
		names = append(names, name)
	}
	return names
}
