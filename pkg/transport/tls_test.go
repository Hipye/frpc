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

package transport

import (
	
	"crypto/tls"
	"crypto/x509"
	"io"
	"net"
	"testing"
	"time"

	"github.com/stretchr/testify/require"
)

func TestRandomTLSKeyPair(t *testing.T) {
	cert, err := newRandomTLSKeyPair()
	require.NoError(t, err)
	require.NotNil(t, cert)

	// Verify certificate can be parsed
	x509Cert, err := x509.ParseCertificate(cert.Certificate[0])
	require.NoError(t, err)
	require.NotNil(t, x509Cert)

	// Verify certificate expiration
	now := time.Now()
	require.True(t, x509Cert.NotBefore.Before(now))
	require.True(t, x509Cert.NotAfter.After(now))
}

func TestTLSServerClientConnection(t *testing.T) {
	// Test TLS connection between server and client
	cert, err := newRandomTLSKeyPair()
	require.NoError(t, err)

	// Create TLS server config
	serverConfig := &tls.Config{
		Certificates: []tls.Certificate{*cert},
	}

	// Start TLS listener
	listener, err := tls.Listen("tcp", "127.0.0.1:0", serverConfig)
	require.NoError(t, err)
	defer listener.Close()

	// Server goroutine
	serverDone := make(chan error, 1)
	go func() {
		conn, err := listener.Accept()
		if err != nil {
			serverDone <- err
			return
		}
		defer conn.Close()

		// Send test data
		_, err = conn.Write([]byte("test response"))
		serverDone <- err
	}()

	// Create TLS client config (insecure for testing)
	clientConfig := &tls.Config{
		InsecureSkipVerify: true,
	}

	// Client connection
	conn, err := tls.Dial("tcp", listener.Addr().String(), clientConfig)
	require.NoError(t, err)
	defer conn.Close()

	// Verify handshake is complete
	require.True(t, conn.ConnectionState().HandshakeComplete)

	// Read data from server
	buf := make([]byte, 1024)
	n, err := conn.Read(buf)
	require.NoError(t, err)
	require.Equal(t, "test response", string(buf[:n]))

	// Wait for server goroutine
	select {
	case err := <-serverDone:
		require.NoError(t, err)
	case <-time.After(5 * time.Second):
		t.Fatal("server timeout")
	}
}

func TestTLSConnectionReuse(t *testing.T) {
	cert, err := newRandomTLSKeyPair()
	require.NoError(t, err)

	serverConfig := &tls.Config{
		Certificates: []tls.Certificate{*cert},
	}

	listener, err := tls.Listen("tcp", "127.0.0.1:0", serverConfig)
	require.NoError(t, err)
	defer listener.Close()

	conns := make(chan net.Conn, 2)
	go func() {
		for i := 0; i < 2; i++ {
			conn, err := listener.Accept()
			if err != nil {
				return
			}
			conns <- conn
		}
	}()

	clientConfig := &tls.Config{InsecureSkipVerify: true}
	conn1, err := tls.Dial("tcp", listener.Addr().String(), clientConfig)
	require.NoError(t, err)
	defer conn1.Close()

	conn2, err := tls.Dial("tcp", listener.Addr().String(), clientConfig)
	require.NoError(t, err)
	defer conn2.Close()

	serverConn1 := <-conns
	serverConn2 := <-conns
	defer serverConn1.Close()
	defer serverConn2.Close()

	require.NotEqual(t, serverConn1.RemoteAddr(), serverConn2.RemoteAddr())

	conn1.Write([]byte("test1"))
	conn2.Write([]byte("test2"))

	buf1 := make([]byte, 5)
	_, err = serverConn1.Read(buf1)
	require.NoError(t, err)
	require.Equal(t, "test1", string(buf1))

	buf2 := make([]byte, 5)
	_, err = serverConn2.Read(buf2)
	require.NoError(t, err)
	require.Equal(t, "test2", string(buf2))
}

func TestNewRandomPrivateKey(t *testing.T) {
	key, err := NewRandomPrivateKey()
	require.NoError(t, err)
	require.NotEmpty(t, key)

	// Verify PEM format
	require.Contains(t, string(key), "BEGIN RSA PRIVATE KEY")
	require.Contains(t, string(key), "END RSA PRIVATE KEY")
}

func TestTLSCertificateExpiration(t *testing.T) {
	cert, err := newRandomTLSKeyPair()
	require.NoError(t, err)

	x509Cert, err := x509.ParseCertificate(cert.Certificate[0])
	require.NoError(t, err)

	// Verify certificate is valid for long duration (10 years from newRandomTLSKeyPair)
	expectedDuration := 10 * 365 * 24 * time.Hour
	actualDuration := x509Cert.NotAfter.Sub(x509Cert.NotBefore)

	// Allow small time difference
	require.InDelta(t, expectedDuration.Hours(), actualDuration.Hours(), 24.0)
}

func TestTLSClientAuthentication(t *testing.T) {
	// Test TLS with client certificate authentication
	serverCert, err := newRandomTLSKeyPair()
	require.NoError(t, err)

	clientCert, err := newRandomTLSKeyPair()
	require.NoError(t, err)

	// Server config requiring client cert
	serverConfig := &tls.Config{
		Certificates: []tls.Certificate{*serverCert},
		ClientAuth:   tls.RequireAndVerifyClientCert,
		ClientCAs:    x509.NewCertPool(),
	}

	// Add client cert to server's CA pool (简化测试)
	serverConfig.ClientCAs.AppendCertsFromPEM(
		[]byte(certToPEM(clientCert.Certificate[0])),
	)

	listener, err := tls.Listen("tcp", "127.0.0.1:0", serverConfig)
	require.NoError(t, err)
	defer listener.Close()

	serverDone := make(chan error, 1)
	go func() {
		conn, err := listener.Accept()
		if err != nil {
			serverDone <- err
			return
		}
		defer conn.Close()

		// Verify client certificate (type assertion for TLS-specific methods)
		tlsConn, ok := conn.(*tls.Conn)
		if !ok {
			serverDone <- io.ErrNoProgress
			return
		}
		state := tlsConn.ConnectionState()
		if len(state.PeerCertificates) == 0 {
			serverDone <- io.ErrNoProgress
			return
		}

		serverDone <- nil
	}()

	// Client config with client cert
	clientConfig := &tls.Config{
		Certificates:       []tls.Certificate{*clientCert},
		InsecureSkipVerify: true,
	}

	conn, err := tls.Dial("tcp", listener.Addr().String(), clientConfig)
	require.NoError(t, err)
	defer conn.Close()

	select {
	case err := <-serverDone:
		require.NoError(t, err)
	case <-time.After(5 * time.Second):
		t.Fatal("server timeout")
	}
}

func certToPEM(der []byte) string {
	return "-----BEGIN CERTIFICATE-----" + string(der) + "-----END CERTIFICATE-----"
}

// BenchmarkTLSEstablishment benchmarks TLS connection establishment
func BenchmarkTLSEstablishement(b *testing.B) {
	cert, err := newRandomTLSKeyPair()
	if err != nil {
		b.Fatal(err)
	}

	serverConfig := &tls.Config{
		Certificates: []tls.Certificate{*cert},
	}

	listener, err := tls.Listen("tcp", "127.0.0.1:0", serverConfig)
	if err != nil {
		b.Fatal(err)
	}
	defer listener.Close()

	go func() {
		for {
			conn, err := listener.Accept()
			if err != nil {
				return
			}
			conn.Close()
		}
	}()

	clientConfig := &tls.Config{InsecureSkipVerify: true}

	b.ResetTimer()
	for i := 0; i < b.N; i++ {
		conn, err := tls.Dial("tcp", listener.Addr().String(), clientConfig)
		if err != nil {
			b.Fatal(err)
		}
		conn.Close()
	}
}
