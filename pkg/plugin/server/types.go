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

package server

import "encoding/json"

// Request represents a plugin request from frps
type Request struct {
	Version string                 `json:"version"`
	Type    string                 `json:"type"`
	Content json.RawMessage        `json:"content"`
	Ret     map[string]interface{} `json:"ret"`
}

// Response represents a plugin response to frps
type Response struct {
	Reject    bool                   `json:"reject"`
	Unchanged bool                   `json:"unchanged"`
	Ret       map[string]interface{} `json:"ret"`
}

// NewRequest creates a new plugin request
func NewRequest(typ string) *Request {
	return &Request{
		Version: "1.0",
		Type:    typ,
		Ret:     make(map[string]interface{}),
	}
}

// NewResponse creates a new plugin response
func NewResponse() *Response {
	return &Response{
		Ret: make(map[string]interface{}),
	}
}
