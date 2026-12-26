package data_plane

import (
	"encoding/json"
	"errors"
	"net"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"
	"time"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
	disk_manager "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/disk_manager/mock"
	real_disk_manager "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/disk_manager/real"
	http_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/http_adapter/mock"
	real_http_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/http_adapter/real"
	json_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/json_adapter/mock"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

func TestStartJobSuccess(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.PostMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
	}

	diskManager := &disk_manager.MockDiskManager{}
	diskManager.ReadFileMethod.ReturnValue = []byte("print('hello')")

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	startJob := newStartJob(client, diskManager)

	jobService := service.Service{
		ID:   "job-123",
		Name: "hello-python",
		Resources: resource.Resource{
			CPU:    1,
			Memory: 512,
		},
		App: app.App{
			CodePath: "hello.py",
			Command:  "python3 hello.py",
		},
	}

	err := startJob.execute(jobService)

	if err != nil {
		t.Fatalf("expected no error, got: %v", err)
	}

	if !diskManager.ReadFileMethod.Called {
		t.Fatal("expected disk manager ReadFile to be called")
	}

	if !httpAdapter.PostMethod.Called {
		t.Fatal("expected HTTP Post to be called")
	}

	if httpAdapter.PostMethod.CallCount != 1 {
		t.Fatalf("expected 1 POST call, got %d", httpAdapter.PostMethod.CallCount)
	}

	postInput := httpAdapter.PostMethod.Inputs[0]

	expectedURL := "http://localhost:8000/start_job"

	if postInput.URL != expectedURL {
		t.Fatalf("expected URL %s, got %s", expectedURL, postInput.URL)
	}

	if postInput.ContentType != "application/json" {
		t.Fatalf("expected application/json, got %s", postInput.ContentType)
	}

	var request StartJobRequest

	if err := json.Unmarshal(postInput.Body, &request); err != nil {
		t.Fatalf("failed to unmarshal request body: %v", err)
	}

	if request.ID != "job-123" {
		t.Errorf("expected job ID job-123, got %s", request.ID)
	}

	if request.Name != "hello-python" {
		t.Errorf("expected name hello-python, got %s", request.Name)
	}

	if request.CPU != 1 || request.Memory != 512 {
		t.Errorf("unexpected resources: CPU=%v Memory=%v", request.CPU, request.Memory)
	}

	if request.Path != "hello.py" {
		t.Errorf("expected path hello.py, got %s", request.Path)
	}

	if request.Command != "python3 hello.py" {
		t.Errorf("unexpected command: %s", request.Command)
	}

	if len(request.File) != len("print('hello')") {
		t.Fatalf("expected file length %d, got %d", len("print('hello')"), len(request.File))
	}

	if len(request.Environment) != 0 {
		t.Errorf("expected empty environment, got %v", request.Environment)
	}
}

func TestStartJobDiskReadFailure(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}

	diskManager := &disk_manager.MockDiskManager{}
	diskManager.ReadFileMethod.Err = errors.New("file not found")

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	startJob := newStartJob(client, diskManager)

	err := startJob.execute(service.Service{})

	if err == nil {
		t.Fatal("expected error when disk manager cannot read file")
	}

	if !strings.Contains(err.Error(), "failed to read application file") {
		t.Fatalf("expected file read error, got: %v", err)
	}

	if httpAdapter.PostMethod.Called {
		t.Fatal("HTTP Post should not be called when file reading fails")
	}
}

func TestStartJobHTTPFailure(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.PostMethod.ReturnValue = application.HttpResponse{
		StatusCode: 500,
		Body:       []byte("internal server error"),
	}

	diskManager := &disk_manager.MockDiskManager{}
	diskManager.ReadFileMethod.ReturnValue = []byte("print('hello')")

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	startJob := newStartJob(client, diskManager)

	err := startJob.execute(service.Service{})

	if err == nil {
		t.Fatal("expected error for HTTP 500")
	}

	if !strings.Contains(err.Error(), "HTTP 500") {
		t.Fatalf("expected HTTP status in error, got: %v", err)
	}

	if !strings.Contains(err.Error(), "internal server error") {
		t.Fatalf("expected response body in error, got: %v", err)
	}

	var dataPlaneErr *application.DataPlaneError
	if !errors.As(err, &dataPlaneErr) {
		t.Fatalf("expected DataPlaneError, got: %T", err)
	}

	if dataPlaneErr.StatusCode != 500 {
		t.Fatalf("expected status code 500, got: %d", dataPlaneErr.StatusCode)
	}
}

func TestStartJobAdapterFailure(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.PostMethod.Err = errors.New("connection refused")

	diskManager := &disk_manager.MockDiskManager{}
	diskManager.ReadFileMethod.ReturnValue = []byte("print('hello')")

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	startJob := newStartJob(client, diskManager)

	err := startJob.execute(service.Service{})

	if err == nil {
		t.Fatal("expected error when HTTP adapter fails")
	}

	if !strings.Contains(err.Error(), "failed to send start job request") {
		t.Fatalf("expected wrapped adapter error, got: %v", err)
	}

	if !strings.Contains(err.Error(), "connection refused") {
		t.Fatalf("expected underlying error, got: %v", err)
	}
}

func TestStartJobTimeout(t *testing.T) {
	// The data plane answers slower than the client timeout
	server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		select {
		case <-time.After(time.Second):
		case <-r.Context().Done():
		}
	}))
	defer server.Close()

	diskManager := &disk_manager.MockDiskManager{}
	diskManager.ReadFileMethod.ReturnValue = []byte("print('hello')")

	httpAdapter := real_http_adapter.New(
		&real_disk_manager.DiskManager{},
		&http.Client{Timeout: 50 * time.Millisecond},
	)

	client := newDataPlaneClient(server.URL, &json_adapter.MockJsonAdapter{}, httpAdapter)
	startJob := newStartJob(client, diskManager)

	err := startJob.execute(service.Service{})

	if err == nil {
		t.Fatal("expected error when the data plane times out")
	}

	var netErr net.Error
	if !errors.As(err, &netErr) || !netErr.Timeout() {
		t.Fatalf("expected a timeout error, got: %v", err)
	}

	var dataPlaneErr *application.DataPlaneError
	if errors.As(err, &dataPlaneErr) {
		t.Fatalf("a timeout should not be reported as a data plane HTTP error, got: %v", err)
	}
}
