package bootstrap

import (
	"bytes"
	"io"
	"mime/multipart"
	"net/http"
	"net/http/httptest"
	"os"
	"path/filepath"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
)

type sourceFile struct{ *bytes.Reader }

func (f sourceFile) Close() error { return nil }

type upload struct{}

func (upload) Filename() string { return "main.go" }
func (upload) Size() int        { return 12 }
func (upload) Open() (multipart.File, error) {
	return sourceFile{bytes.NewReader([]byte("package main"))}, nil
}

func TestInfrastructureWiring(t *testing.T) {
	var requests atomic.Int32

	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		requests.Add(1)

		if r.URL.Path != "/worker/job_resources/job-1" {
			t.Errorf("unexpected path: %s", r.URL.Path)
		}

		if r.Method != http.MethodGet {
			t.Errorf("unexpected method: %s", r.Method)
		}

		w.Header().Set("Content-Type", "application/json")
		_, _ = io.WriteString(w, `{
			"cpu_usage": 1,
			"memory_usage": 128,
			"is_error": false,
			"message": "",
			"error": null
		}`)
	}))
	defer server.Close()

	root := filepath.Join(t.TempDir(), "code")

	b, err := New(Config{
		DataPlaneURL:  server.URL + "/worker/",
		CodeDirectory: root,
		HTTPTimeout:   time.Second,
	})
	if err != nil {
		t.Fatal(err)
	}

	t.Cleanup(func() { _ = b.Close() })

	if requests.Load() != 0 {
		t.Fatal("bootstrap must not contact worker")
	}

	if b.DataPlane() == nil || b.ServiceRepository() == nil || b.CodeRepository() == nil {
		t.Fatal("nil dependency")
	}

	if b.DataPlane() != b.DataPlane() ||
		b.ServiceRepository() != b.ServiceRepository() ||
		b.CodeRepository() != b.CodeRepository() {
		t.Fatal("getters created new instances")
	}

	if err := b.ServiceRepository().Create(service.Service{ID: "job-1"}); err != nil {
		t.Fatal(err)
	}

	if _, err := b.ServiceRepository().Get("job-1"); err != nil {
		t.Fatal(err)
	}

	resource, err := b.DataPlane().GetJobResources("job-1")
	if err != nil ||
		resource.CPU != 1 ||
		resource.Memory != 128 ||
		requests.Load() != 1 {
		t.Fatalf("worker wiring: %+v, %v", resource, err)
	}

	path, err := b.CodeRepository().Save(upload{})
	if err != nil {
		t.Fatal(err)
	}

	data, err := os.ReadFile(path)
	if err != nil || string(data) != "package main" {
		t.Fatalf("code wiring: %q, %v", data, err)
	}

	if err := b.Close(); err != nil {
		t.Fatal(err)
	}

	if err := b.Close(); err != nil {
		t.Fatal(err)
	}

	if _, err := os.Stat(path); err != nil {
		t.Fatal("shutdown removed saved code", err)
	}

	if err := b.CodeRepository().Delete(path); err != nil {
		t.Fatal(err)
	}

	if _, err := os.Stat(path); !os.IsNotExist(err) {
		t.Fatalf("delete failed: %v", err)
	}
}

func TestInvalidConfiguration(t *testing.T) {
	for _, endpoint := range []string{
		"",
		"://",
		"localhost:8000",
		"ftp://localhost",
		"http://user:password@localhost",
		"http://localhost?token=x",
		"http://localhost/#fragment",
	} {
		t.Run(endpoint, func(t *testing.T) {
			root := filepath.Join(t.TempDir(), "untouched")

			b, err := New(Config{
				DataPlaneURL:  endpoint,
				CodeDirectory: root,
				HTTPTimeout:   time.Second,
			})

			if b != nil || err == nil {
				t.Fatal("expected URL failure")
			}

			if _, err := os.Stat(root); !os.IsNotExist(err) {
				t.Fatal("invalid config created directory")
			}
		})
	}

	for _, timeout := range []time.Duration{0, -time.Second} {
		if _, err := New(Config{
			DataPlaneURL:  "http://localhost",
			CodeDirectory: t.TempDir(),
			HTTPTimeout:   timeout,
		}); err == nil {
			t.Fatal("accepted invalid timeout")
		}
	}

	if _, err := New(Config{
		DataPlaneURL:  "http://localhost",
		CodeDirectory: " ",
		HTTPTimeout:   time.Second,
	}); err == nil {
		t.Fatal("accepted empty directory")
	}

	root := filepath.Join(t.TempDir(), "file")

	if err := os.WriteFile(root, []byte("keep"), 0600); err != nil {
		t.Fatal(err)
	}

	if b, err := New(Config{
		DataPlaneURL:  "http://localhost",
		CodeDirectory: root,
		HTTPTimeout:   time.Second,
	}); b != nil || err == nil || !strings.Contains(err.Error(), "code directory") {
		t.Fatalf("expected directory initialization failure: %v", err)
	}

	if data, _ := os.ReadFile(root); string(data) != "keep" {
		t.Fatal("failure modified existing file")
	}
}

func TestIndependentBootstraps(t *testing.T) {
	config := Config{
		DataPlaneURL:  "http://127.0.0.1:1",
		CodeDirectory: t.TempDir(),
		HTTPTimeout:   time.Second,
	}

	a, err := New(config)
	if err != nil {
		t.Fatal(err)
	}
	defer a.Close()

	b, err := New(config)
	if err != nil {
		t.Fatal(err)
	}
	defer b.Close()

	if err := a.ServiceRepository().Create(service.Service{ID: "only-a"}); err != nil {
		t.Fatal(err)
	}

	if _, err := b.ServiceRepository().Get("only-a"); err == nil {
		t.Fatal("bootstrap instances share global repository")
	}
}

func TestConfiguredHTTPTimeout(t *testing.T) {
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		<-r.Context().Done()
	}))
	defer server.Close()

	b, err := New(Config{
		DataPlaneURL:  server.URL,
		CodeDirectory: t.TempDir(),
		HTTPTimeout:   20 * time.Millisecond,
	})
	if err != nil {
		t.Fatal(err)
	}
	defer b.Close()

	if _, err := b.DataPlane().GetJobResources("job"); err == nil {
		t.Fatal("expected timeout")
	}
}
