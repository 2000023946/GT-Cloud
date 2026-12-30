package data_plane

import (
	"errors"
	"strings"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/job_logs"
	http_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/http_adapter/mock"
	json_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/json_adapter/mock"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

func TestGetJobLogsSuccess(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
		Body:       []byte(`{"is_error":false,"message":"","stdout":"Hello from workload","stderr":"","error":null}`),
	}

	jsonAdapter := &json_adapter.MockJsonAdapter{}

	client := newDataPlaneClient(
		"http://localhost:8000",
		jsonAdapter,
		httpAdapter,
	)

	getJobLogs := newGetJobLogs(client)

	result, err := getJobLogs.execute("job-123")

	if err != nil {
		t.Fatalf("expected no error, got: %v", err)
	}

	if !httpAdapter.GetMethod.Called {
		t.Fatal("expected HTTP Get to be called")
	}

	if httpAdapter.GetMethod.CallCount != 1 {
		t.Fatalf("expected 1 GET call, got %d", httpAdapter.GetMethod.CallCount)
	}

	expectedURL := "http://localhost:8000/job_logs/job-123"

	if httpAdapter.GetMethod.Inputs[0] != expectedURL {
		t.Fatalf("expected URL %s, got %s", expectedURL, httpAdapter.GetMethod.Inputs[0])
	}

	if !jsonAdapter.UnmarshalMethod.Called {
		t.Fatal("expected JSON Unmarshal to be called")
	}

	expected := job_logs.JobLogs{
		Stdout: "Hello from workload",
		Stderr: "",
	}

	if result != expected {
		t.Errorf("expected logs %+v, got %+v", expected, result)
	}
}

func TestGetJobLogsHTTPFailure(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
		StatusCode: 500,
		Body:       []byte("internal server error"),
	}

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	getJobLogs := newGetJobLogs(client)

	result, err := getJobLogs.execute("job-123")

	if err == nil {
		t.Fatal("expected error for HTTP 500")
	}

	if result != (job_logs.JobLogs{}) {
		t.Errorf("expected empty logs, got %+v", result)
	}

	var dataPlaneErr *application.DataPlaneError

	if !errors.As(err, &dataPlaneErr) {
		t.Fatalf("expected application.DataPlaneError, got: %T: %v", err, err)
	}

	if dataPlaneErr.StatusCode != 500 {
		t.Errorf("expected status code 500, got %d", dataPlaneErr.StatusCode)
	}

	if !strings.Contains(dataPlaneErr.Body, "internal server error") {
		t.Errorf("expected response body in error, got: %s", dataPlaneErr.Body)
	}
}

func TestGetJobLogsNotFound(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
		StatusCode: 404,
		Body:       []byte(`{"is_error":true,"message":"Stderr retrieval failed: FileNotFound"}`),
	}

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	getJobLogs := newGetJobLogs(client)

	result, err := getJobLogs.execute("nonexistent-job-id")

	if err == nil {
		t.Fatal("expected error for HTTP 404")
	}

	if result != (job_logs.JobLogs{}) {
		t.Errorf("expected empty logs, got %+v", result)
	}

	var dataPlaneErr *application.DataPlaneError

	if !errors.As(err, &dataPlaneErr) {
		t.Fatalf("expected application.DataPlaneError, got: %T: %v", err, err)
	}

	if dataPlaneErr.StatusCode != 404 {
		t.Errorf("expected status code 404, got %d", dataPlaneErr.StatusCode)
	}

	if !strings.Contains(dataPlaneErr.Body, "FileNotFound") {
		t.Errorf("expected FileNotFound in response body, got: %s", dataPlaneErr.Body)
	}
}

func TestGetJobLogsUnmarshalFailure(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
		Body:       []byte("invalid JSON"),
	}

	jsonAdapter := &json_adapter.MockJsonAdapter{}
	jsonAdapter.UnmarshalMethod.Err = errors.New("invalid JSON")

	client := newDataPlaneClient(
		"http://localhost:8000",
		jsonAdapter,
		httpAdapter,
	)

	getJobLogs := newGetJobLogs(client)

	result, err := getJobLogs.execute("job-123")

	if err == nil {
		t.Fatal("expected JSON unmarshal error")
	}

	if result != (job_logs.JobLogs{}) {
		t.Errorf("expected empty logs, got %+v", result)
	}

	if !strings.Contains(err.Error(), "failed to unmarshal job logs") {
		t.Fatalf("expected unmarshal error, got: %v", err)
	}
}

func TestGetJobLogsDataPlaneError(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
		Body:       []byte(`{"is_error":true,"message":"job not found","stdout":"","stderr":"","error":null}`),
	}

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	getJobLogs := newGetJobLogs(client)

	result, err := getJobLogs.execute("job-123")

	if err == nil {
		t.Fatal("expected data plane error")
	}

	if result != (job_logs.JobLogs{}) {
		t.Errorf("expected empty logs, got %+v", result)
	}

	if !strings.Contains(err.Error(), "data plane error: job not found") {
		t.Fatalf("expected data plane error message, got: %v", err)
	}
}

func TestGetJobLogsAdapterFailure(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.Err = errors.New("connection refused")

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	getJobLogs := newGetJobLogs(client)

	result, err := getJobLogs.execute("job-123")

	if err == nil {
		t.Fatal("expected HTTP adapter error")
	}

	if result != (job_logs.JobLogs{}) {
		t.Errorf("expected empty logs, got %+v", result)
	}

	if !strings.Contains(err.Error(), "failed to fetch job logs") {
		t.Fatalf("expected wrapped adapter error, got: %v", err)
	}

	if !strings.Contains(err.Error(), "connection refused") {
		t.Fatalf("expected underlying error, got: %v", err)
	}
}
