package data_plane

import (
	"errors"
	"strings"
	"testing"

	http_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/http_adapter/mock"
	json_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/json_adapter/mock"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

func TestDeleteJobSuccess(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.DeleteMethod.ReturnValue = application.HttpResponse{
		StatusCode: 204,
	}

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	deleteJob := newDeleteJob(client)

	err := deleteJob.execute("job-123")

	if err != nil {
		t.Fatalf("expected no error, got: %v", err)
	}

	if !httpAdapter.DeleteMethod.Called {
		t.Fatal("expected HTTP Delete to be called")
	}

	if httpAdapter.DeleteMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", httpAdapter.DeleteMethod.CallCount)
	}

	expectedURL := "http://localhost:8000/delete_job/job-123"

	if httpAdapter.DeleteMethod.Inputs[0] != expectedURL {
		t.Fatalf(
			"expected URL %s, got %s",
			expectedURL,
			httpAdapter.DeleteMethod.Inputs[0],
		)
	}
}

func TestDeleteJobHTTPNotFound(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.DeleteMethod.ReturnValue = application.HttpResponse{
		StatusCode: 404,
		Body:       []byte("job not found"),
	}

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	deleteJob := newDeleteJob(client)

	err := deleteJob.execute("job-123")

	if err == nil {
		t.Fatal("expected an error for HTTP 404")
	}

	var dataPlaneErr *application.DataPlaneError

	if !errors.As(err, &dataPlaneErr) {
		t.Fatalf("expected DataPlaneError, got: %T (%v)", err, err)
	}

	if dataPlaneErr.StatusCode != 404 {
		t.Fatalf("expected status code 404, got %d", dataPlaneErr.StatusCode)
	}

	if dataPlaneErr.Body != "job not found" {
		t.Fatalf("expected response body 'job not found', got: %s", dataPlaneErr.Body)
	}
}

func TestDeleteJobHTTPInternalServerError(t *testing.T) {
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

	deleteJob := newDeleteJob(client)

	err := deleteJob.execute("job-123")

	if err == nil {
		t.Fatal("expected an error for HTTP 500")
	}

	var dataPlaneErr *application.DataPlaneError

	if !errors.As(err, &dataPlaneErr) {
		t.Fatalf("expected DataPlaneError, got: %T (%v)", err, err)
	}

	if dataPlaneErr.StatusCode != 500 {
		t.Fatalf("expected status code 500, got %d", dataPlaneErr.StatusCode)
	}

	if dataPlaneErr.Body != "internal server error" {
		t.Fatalf("expected response body 'internal server error', got: %s", dataPlaneErr.Body)
	}
}

func TestDeleteJobAdapterFailure(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.DeleteMethod.Err = errors.New("connection refused")

	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		httpAdapter,
	)

	deleteJob := newDeleteJob(client)

	err := deleteJob.execute("job-123")

	if err == nil {
		t.Fatal("expected an error when HTTP adapter fails")
	}

	if !strings.Contains(err.Error(), "failed to delete job") {
		t.Fatalf("expected wrapped adapter error, got: %v", err)
	}

	if !strings.Contains(err.Error(), "connection refused") {
		t.Fatalf("expected underlying error, got: %v", err)
	}
}
