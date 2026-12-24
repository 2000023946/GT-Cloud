package data_plane

import (
	"errors"
	"strings"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
	http_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/http_adapter/mock"
	json_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/json_adapter/mock"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

func TestGetJobResourcesSuccess(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
		Body:       []byte(`{"cpu_usage":1.5,"memory_usage":512,"is_error":false,"message":"","error":null}`),
	}

	jsonAdapter := &json_adapter.MockJsonAdapter{}

	client := newDataPlaneClient(
		"http://localhost:8000",
		jsonAdapter,
		httpAdapter,
	)

	getJobResources := newGetJobResources(client)

	result, err := getJobResources.execute("job-123")

	if err != nil {
		t.Fatalf("expected no error, got: %v", err)
	}

	if !httpAdapter.GetMethod.Called {
		t.Fatal("expected HTTP Get to be called")
	}

	if httpAdapter.GetMethod.CallCount != 1 {
		t.Fatalf("expected 1 GET call, got %d", httpAdapter.GetMethod.CallCount)
	}

	expectedURL := "http://localhost:8000/job_resources/job-123"

	if httpAdapter.GetMethod.Inputs[0] != expectedURL {
		t.Fatalf("expected URL %s, got %s", expectedURL, httpAdapter.GetMethod.Inputs[0])
	}

	if !jsonAdapter.UnmarshalMethod.Called {
		t.Fatal("expected JSON Unmarshal to be called")
	}

	expected := resource.Resource{
		CPU:    1.5,
		Memory: 512,
	}

	if result != expected {
		t.Errorf("expected resources %+v, got %+v", expected, result)
	}
}

func TestGetJobResourcesHTTPFailure(t *testing.T) {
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

	getJobResources := newGetJobResources(client)

	result, err := getJobResources.execute("job-123")

	if err == nil {
		t.Fatal("expected error for HTTP 500")
	}

	if result != (resource.Resource{}) {
		t.Errorf("expected empty resources, got %+v", result)
	}

	if !strings.Contains(err.Error(), "HTTP 500") {
		t.Fatalf("expected HTTP status in error, got: %v", err)
	}

	if !strings.Contains(err.Error(), "internal server error") {
		t.Fatalf("expected response body in error, got: %v", err)
	}
}

func TestGetJobResourcesUnmarshalFailure(t *testing.T) {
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

	getJobResources := newGetJobResources(client)

	result, err := getJobResources.execute("job-123")

	if err == nil {
		t.Fatal("expected JSON unmarshal error")
	}

	if result != (resource.Resource{}) {
		t.Errorf("expected empty resources, got %+v", result)
	}

	if !strings.Contains(err.Error(), "failed to unmarshal job resources") {
		t.Fatalf("expected unmarshal error, got: %v", err)
	}
}

func TestGetJobResourcesDataPlaneError(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
		Body:       []byte(`{"cpu_usage":0,"memory_usage":0,"is_error":true,"message":"job not found","error":null}`),
	}

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	getJobResources := newGetJobResources(client)

	result, err := getJobResources.execute("job-123")

	if err == nil {
		t.Fatal("expected data plane error")
	}

	if result != (resource.Resource{}) {
		t.Errorf("expected empty resources, got %+v", result)
	}

	if !strings.Contains(err.Error(), "data plane error: job not found") {
		t.Fatalf("expected data plane error message, got: %v", err)
	}
}

func TestGetJobResourcesAdapterFailure(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.Err = errors.New("connection refused")

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	getJobResources := newGetJobResources(client)

	result, err := getJobResources.execute("job-123")

	if err == nil {
		t.Fatal("expected HTTP adapter error")
	}

	if result != (resource.Resource{}) {
		t.Errorf("expected empty resources, got %+v", result)
	}

	if !strings.Contains(err.Error(), "failed to fetch job resources") {
		t.Fatalf("expected wrapped adapter error, got: %v", err)
	}

	if !strings.Contains(err.Error(), "connection refused") {
		t.Fatalf("expected underlying error, got: %v", err)
	}
}
