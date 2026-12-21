package data_plane

import (
	"errors"
	"reflect"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/globals"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
	http_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/http_adapter/mock"
	json_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/json_adapter/mock"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

func TestDataPlane_GetAllJobs(t *testing.T) {
	t.Run("successful retrieval of multiple jobs", func(t *testing.T) {
		expectedJobs := []service.Service{
			{ID: "job-1"},
			{ID: "job-2"},
		}

		jsonAdapter := &json_adapter.MockJsonAdapter{
			// Configure the mock to populate the GetAllJobsResponse.
		}

		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
			StatusCode: 200,
			Body: []byte(`{
				"jobs": ["job-1", "job-2"],
				"is_error": false,
				"message": "Jobs successfully retrieved!",
				"error": null
			}`),
		}

		dataPlane := &DataPlane{
			jsonAdapter: jsonAdapter,
			httpAdapter: httpAdapter,
		}

		result, err := dataPlane.GetAllJobs()

		if err != nil {
			t.Fatalf("expected no error, got: %v", err)
		}

		if !reflect.DeepEqual(result, expectedJobs) {
			t.Errorf("expected jobs %+v, got %+v", expectedJobs, result)
		}

		if !httpAdapter.GetMethod.Called {
			t.Error("expected HTTP GET to be called")
		}

		if !jsonAdapter.UnmarshalMethod.Called {
			t.Error("expected JSON Unmarshal to be called")
		}

		expectedURL := globals.DataPlaneUrl + "/jobs"
		if httpAdapter.GetMethod.Inputs[0] != expectedURL {
			t.Errorf("expected URL %q, got %q",
				expectedURL, httpAdapter.GetMethod.Inputs[0])
		}
	})

	t.Run("HTTP GET returns error", func(t *testing.T) {
		jsonAdapter := &json_adapter.MockJsonAdapter{}

		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.GetMethod.Err = errors.New("connection failed")

		dataPlane := &DataPlane{
			jsonAdapter: jsonAdapter,
			httpAdapter: httpAdapter,
		}

		result, err := dataPlane.GetAllJobs()

		if err == nil {
			t.Fatal("expected error when HTTP GET fails")
		}

		if result != nil {
			t.Errorf("expected nil jobs, got %+v", result)
		}

		if jsonAdapter.UnmarshalMethod.Called {
			t.Error("JSON Unmarshal should not be called after HTTP failure")
		}
	})

	t.Run("JSON unmarshalling returns error", func(t *testing.T) {
		jsonAdapter := &json_adapter.MockJsonAdapter{}
		jsonAdapter.UnmarshalMethod.Err = errors.New("invalid JSON")

		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
			StatusCode: 200,
			Body:       []byte("invalid JSON"),
		}

		dataPlane := &DataPlane{
			jsonAdapter: jsonAdapter,
			httpAdapter: httpAdapter,
		}

		result, err := dataPlane.GetAllJobs()

		if err == nil {
			t.Fatal("expected error when JSON unmarshalling fails")
		}

		if result != nil {
			t.Errorf("expected nil jobs, got %+v", result)
		}

		if !jsonAdapter.UnmarshalMethod.Called {
			t.Error("expected JSON Unmarshal to be called")
		}
	})

	t.Run("data plane returns an error response", func(t *testing.T) {
		jsonAdapter := &json_adapter.MockJsonAdapter{}

		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
			StatusCode: 500,
			Body: []byte(`{
				"jobs": [],
				"is_error": true,
				"message": "Failed to retrieve jobs",
				"error": {"RuntimeRetrievalFailed": "runtime unavailable"}
			}`),
		}

		dataPlane := &DataPlane{
			jsonAdapter: jsonAdapter,
			httpAdapter: httpAdapter,
		}

		result, err := dataPlane.GetAllJobs()

		if err == nil {
			t.Fatal("expected error when data plane returns an error response")
		}

		if result != nil {
			t.Errorf("expected nil jobs, got %+v", result)
		}
	})

	t.Run("successful retrieval of empty job list", func(t *testing.T) {
		jsonAdapter := &json_adapter.MockJsonAdapter{}

		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
			StatusCode: 200,
			Body: []byte(`{
				"jobs": [],
				"is_error": false,
				"message": "Jobs successfully retrieved!",
				"error": null
			}`),
		}

		dataPlane := &DataPlane{
			jsonAdapter: jsonAdapter,
			httpAdapter: httpAdapter,
		}

		result, err := dataPlane.GetAllJobs()

		if err != nil {
			t.Fatalf("expected no error, got: %v", err)
		}

		if len(result) != 0 {
			t.Errorf("expected empty jobs list, got %+v", result)
		}
	})
}
