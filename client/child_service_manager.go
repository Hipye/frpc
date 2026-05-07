// Copyright 2023 The frp Authors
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
	"sync"
	"time"

	v1 "github.com/fatedier/frp/pkg/config/v1"
	"github.com/fatedier/frp/pkg/util/log"
)

type ChildServiceManager struct {
	mu                       sync.RWMutex
	services                 map[string]*Service
	parent                   *Service
	gracefulShutdownDuration time.Duration
}

func NewChildServiceManager(parent *Service) *ChildServiceManager {
	return &ChildServiceManager{
		services: make(map[string]*Service),
		parent:   parent,
	}
}

func (m *ChildServiceManager) Get(name string) (*Service, bool) {
	m.mu.RLock()
	defer m.mu.RUnlock()
	svc, ok := m.services[name]
	return svc, ok
}

func (m *ChildServiceManager) Add(name string, svc *Service) {
	m.mu.Lock()
	defer m.mu.Unlock()
	m.services[name] = svc
}

func (m *ChildServiceManager) Remove(name string) {
	m.mu.Lock()
	defer m.mu.Unlock()
	if svc, ok := m.services[name]; ok {
		svc.Close()
		delete(m.services, name)
	}
}

func (m *ChildServiceManager) List() []*Service {
	m.mu.RLock()
	defer m.mu.RUnlock()
	list := make([]*Service, 0, len(m.services))
	for _, svc := range m.services {
		list = append(list, svc)
	}
	return list
}

func (m *ChildServiceManager) CloseAll() {
	m.mu.Lock()
	defer m.mu.Unlock()
	for name, svc := range m.services {
		if m.gracefulShutdownDuration > 0 {
			svc.GracefulClose(m.gracefulShutdownDuration)
		} else {
			svc.Close()
		}
		delete(m.services, name)
	}
}

func (m *ChildServiceManager) Ensure(profileName string, cfg *v1.ClientCommonConfig) (*Service, bool, error) {
	key := profileName
	m.mu.RLock()
	if child, ok := m.services[key]; ok {
		m.mu.RUnlock()
		return child, true, nil
	}
	m.mu.RUnlock()

	cfgCopy := *cfg
	cfgCopy.WebServer = v1.WebServerConfig{}

	child, err := NewService(ServiceOptions{
		Common:         &cfgCopy,
		ProxyCfgs:      []v1.ProxyConfigurer{},
		VisitorCfgs:    []v1.VisitorConfigurer{},
		UnsafeFeatures: m.parent.unsafeFeatures,
		ConfigFilePath: "embedded",
	})
	if err != nil {
		return nil, false, err
	}

	m.mu.Lock()
	if existing, ok := m.services[key]; ok {
		m.mu.Unlock()
		child.Close()
		return existing, true, nil
	}
	m.services[key] = child
	m.mu.Unlock()

	go func() {
		if err := child.Run(context.Background()); err != nil {
			if err != context.Canceled {
				log.Warnf("child service for %s exited: %v", key, err)
			}
		}
	}()
	return child, false, nil
}

func (m *ChildServiceManager) SetGracefulShutdownDuration(d time.Duration) {
	m.mu.Lock()
	defer m.mu.Unlock()
	m.gracefulShutdownDuration = d
}
