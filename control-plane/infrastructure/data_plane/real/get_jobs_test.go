package data_plane

import (
	"errors"
	"strings"
	"testing"

	http_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/http_adapter/mock"
	json_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/json_adapter/mock"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

func TestGetAllJobsSuccess(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
		Body:       []byte(`{"jobs":["job-123","job-456"],"is_error":false,"message":"","error":null}`),
	}

	jsonAdapter := &json_adapter.MockJsonAdapter{}

	client := newDataPlaneClient(
		"http://localhost:8000",
		jsonAdapter,
		httpAdapter,
	)

	getAllJobs := newGetAllJobs(client)

	services, err := getAllJobs.execute()

	if err != nil {
		t.Fatalf("expected no error, got: %v", err)
	}

	if !httpAdapter.GetMethod.Called {
		t.Fatal("expected HTTP Get to be called")
	}

	if httpAdapter.GetMethod.CallCount != 1 {
		t.Fatalf("expected 1 GET call, got %d", httpAdapter.GetMethod.CallCount)
	}

	expectedURL := "http://localhost:8000/jobs"

	if httpAdapter.GetMethod.Inputs[0] != expectedURL {
		t.Fatalf("expected URL %s, got %s", expectedURL, httpAdapter.GetMethod.Inputs[0])
	}

	if !jsonAdapter.UnmarshalMethod.Called {
		t.Fatal("expected JSON Unmarshal to be called")
	}

	if len(services) != 2 {
		t.Fatalf("expected 2 services, got %d", len(services))
	}

	if services[0].ID != "job-123" {
		t.Errorf("expected first job ID job-123, got %s", services[0].ID)
	}

	if services[1].ID != "job-456" {
		t.Errorf("expected second job ID job-456, got %s", services[1].ID)
	}
}

func TestGetAllJobsHTTPFailure(t *testing.T) {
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

	getAllJobs := newGetAllJobs(client)

	services, err := getAllJobs.execute()

	if err == nil {
		t.Fatal("expected error for HTTP 500")
	}

	if services != nil {
		t.Errorf("expected nil services, got %v", services)
	}

	if !strings.Contains(err.Error(), "HTTP 500") {
		t.Fatalf("expected HTTP status in error, got: %v", err)
	}

	if !strings.Contains(err.Error(), "internal server error") {
		t.Fatalf("expected response body in error, got: %v", err)
	}
}

func TestGetAllJobsUnmarshalFailure(t *testing.T) {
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

	getAllJobs := newGetAllJobs(client)

	services, err := getAllJobs.execute()

	if err == nil {
		t.Fatal("expected JSON unmarshal error")
	}

	if services != nil {
		t.Errorf("expected nil services, got %v", services)
	}

	if !strings.Contains(err.Error(), "failed to unmarshal get all jobs") {
		t.Fatalf("expected unmarshal error, got: %v", err)
	}
}

func TestGetAllJobsDataPlaneError(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
		Body:       []byte(`{"jobs":[],"is_error":true,"message":"job retrieval failed","error":null}`),
	}

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	getAllJobs := newGetAllJobs(client)

	services, err := getAllJobs.execute()

	if err == nil {
		t.Fatal("expected data plane error")
	}

	if services != nil {
		t.Errorf("expected nil services, got %v", services)
	}

	if !strings.Contains(err.Error(), "data plane error: job retrieval failed") {
		t.Fatalf("expected data plane error message, got: %v", err)
	}
}

func TestGetAllJobsAdapterFailure(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.Err = errors.New("connection refused")

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	getAllJobs := newGetAllJobs(client)

	services, err := getAllJobs.execute()

	if err == nil {
		t.Fatal("expected HTTP adapter error")
	}

	if services != nil {
		t.Errorf("expected nil services, got %v", services)
	}

	if !strings.Contains(err.Error(), "failed to get all jobs") {
		t.Fatalf("expected wrapped adapter error, got: %v", err)
	}

	if !strings.Contains(err.Error(), "connection refused") {
		t.Fatalf("expected underlying error, got: %v", err)
	}
}
