package data_plane

import (
	"errors"
	"strings"
	"testing"

	http_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/http_adapter/mock"
	json_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/json_adapter/mock"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

func TestDeleteAllJobsSuccess(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.DeleteMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
		Body:       []byte(`{"message":"system reset successfully"}`),
	}

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	deleteAllJobs := newDeleteAllJobs(client)

	err := deleteAllJobs.execute()

	if err != nil {
		t.Fatalf("expected no error, got: %v", err)
	}

	if !httpAdapter.DeleteMethod.Called {
		t.Fatal("expected HTTP Delete to be called")
	}

	if httpAdapter.DeleteMethod.CallCount != 1 {
		t.Fatalf("expected 1 DELETE call, got %d", httpAdapter.DeleteMethod.CallCount)
	}

	expectedURL := "http://localhost:8000/reset"

	if httpAdapter.DeleteMethod.Inputs[0] != expectedURL {
		t.Fatalf("expected URL %s, got %s", expectedURL, httpAdapter.DeleteMethod.Inputs[0])
	}
}

func TestDeleteAllJobsHTTPFailure(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.DeleteMethod.ReturnValue = application.HttpResponse{
		StatusCode: 500,
		Body:       []byte("internal server error"),
	}

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	deleteAllJobs := newDeleteAllJobs(client)

	err := deleteAllJobs.execute()

	if err == nil {
		t.Fatal("expected error for HTTP 500")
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

func TestDeleteAllJobsHTTPBadRequest(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.DeleteMethod.ReturnValue = application.HttpResponse{
		StatusCode: 400,
		Body:       []byte("invalid reset request"),
	}

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	deleteAllJobs := newDeleteAllJobs(client)

	err := deleteAllJobs.execute()

	if err == nil {
		t.Fatal("expected error for HTTP 400")
	}

	var dataPlaneErr *application.DataPlaneError

	if !errors.As(err, &dataPlaneErr) {
		t.Fatalf("expected application.DataPlaneError, got: %T: %v", err, err)
	}

	if dataPlaneErr.StatusCode != 400 {
		t.Errorf("expected status code 400, got %d", dataPlaneErr.StatusCode)
	}

	if !strings.Contains(dataPlaneErr.Body, "invalid reset request") {
		t.Errorf("expected response body in error, got: %s", dataPlaneErr.Body)
	}
}

func TestDeleteAllJobsAdapterFailure(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.DeleteMethod.Err = errors.New("connection refused")

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	deleteAllJobs := newDeleteAllJobs(client)

	err := deleteAllJobs.execute()

	if err == nil {
		t.Fatal("expected HTTP adapter error")
	}

	if !strings.Contains(err.Error(), "failed to reset system") {
		t.Fatalf("expected wrapped adapter error, got: %v", err)
	}

	if !strings.Contains(err.Error(), "connection refused") {
		t.Fatalf("expected underlying error, got: %v", err)
	}

	if !httpAdapter.DeleteMethod.Called {
		t.Fatal("expected HTTP Delete to be called")
	}
}
