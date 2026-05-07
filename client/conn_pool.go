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
	"sync"

	"github.com/prometheus/client_golang/prometheus"
)

var (
	connPoolSize = prometheus.NewGauge(prometheus.GaugeOpts{
		Name: "frp_conn_pool_size",
		Help: "Current connection pool size",
	})

	connPoolHit = prometheus.NewCounter(prometheus.CounterOpts{
		Name: "frp_conn_pool_hits_total",
		Help: "Total connection pool hits",
	})

	connPoolMiss = prometheus.NewCounter(prometheus.CounterOpts{
		Name: "frp_conn_pool_misses_total",
		Help: "Total connection pool misses",
	})
)

func init() {
	prometheus.MustRegister(connPoolSize)
	prometheus.MustRegister(connPoolHit)
	prometheus.MustRegister(connPoolMiss)
}

type monitoredPool struct {
	pool sync.Pool
}

func newMonitoredPool() *monitoredPool {
	return &monitoredPool{
		pool: sync.Pool{
			New: func() interface{} {
				return make([]byte, 4096)
			},
		},
	}
}

func (p *monitoredPool) Get() []byte {
	connPoolSize.Inc()
	connPoolHit.Inc()
	return p.pool.Get().([]byte)
}

func (p *monitoredPool) Put(b []byte) {
	connPoolSize.Dec()
	p.pool.Put(b)
}
