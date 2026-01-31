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
	"testing"

	"github.com/stretchr/testify/require"

	v1 "github.com/fatedier/frp/pkg/config/v1"
	"github.com/fatedier/frp/pkg/policy/security"
)

func TestNewService(t *testing.T) {
	options := ServiceOptions{
		Common: &v1.ClientCommonConfig{
			ServerAddr: "127.0.0.1",
			ServerPort: 7000,
		},
		UnsafeFeatures: &security.UnsafeFeatures{},
		ProxyCfgs:      []v1.ProxyConfigurer{},
		VisitorCfgs:    []v1.VisitorConfigurer{},
	}

	svr, err := NewService(options)
	require.NoError(t, err)
	require.NotNil(t, svr)
	require.NotNil(t, svr.auth)
}

func TestServiceOptionsDefaults(t *testing.T) {
	options := ServiceOptions{
		Common: &v1.ClientCommonConfig{
			ServerAddr: "127.0.0.1",
			ServerPort: 7000,
		},
	}

	err := setServiceOptionsDefault(&options)
	require.NoError(t, err)
	require.NotNil(t, options.ConnectorCreator)
}

func TestServiceConfigValidation(t *testing.T) {
	tests := []struct {
		name    string
		options ServiceOptions
		wantErr bool
	}{
		{
			name: "valid config",
			options: ServiceOptions{
				Common: &v1.ClientCommonConfig{
					ServerAddr: "127.0.0.1",
					ServerPort: 7000,
				},
			},
			wantErr: false,
		},
		{
			name: "missing common config",
			options: ServiceOptions{
				Common: nil,
			},
			wantErr: true,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			_, err := NewService(tt.options)
			if tt.wantErr {
				require.Error(t, err)
			} else {
				require.NoError(t, err)
			}
		})
	}
}

func TestServiceStatusExporter(t *testing.T) {
	options := ServiceOptions{
		Common: &v1.ClientCommonConfig{
			ServerAddr: "127.0.0.1",
			ServerPort: 7000,
		},
		ProxyCfgs:      []v1.ProxyConfigurer{},
		VisitorCfgs:    []v1.VisitorConfigurer{},
		UnsafeFeatures: &security.UnsafeFeatures{},
	}

	svr, err := NewService(options)
	require.NoError(t, err)

	exporter := svr.StatusExporter()
	require.NotNil(t, exporter)

	_, exists := exporter.GetProxyStatus("non_existent_proxy")
	require.False(t, exists)
}

func TestServiceClose(t *testing.T) {
	options := ServiceOptions{
		Common: &v1.ClientCommonConfig{
			ServerAddr: "127.0.0.1",
			ServerPort: 7000,
		},
		ProxyCfgs:      []v1.ProxyConfigurer{},
		VisitorCfgs:    []v1.VisitorConfigurer{},
		UnsafeFeatures: &security.UnsafeFeatures{},
	}

	svr, err := NewService(options)
	require.NoError(t, err)

	svr.Close()
}
