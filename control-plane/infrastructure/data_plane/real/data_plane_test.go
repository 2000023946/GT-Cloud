package data_plane

import (
	"errors"
	"reflect"
	"strings"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/globals"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
	http_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/http_adapter/mock"
	json_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/json_adapter/mock"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

var _ application.IHttpAdapter = (*http_adapter.MockHttpAdapter)(nil)
var _ application.IJsonAdapter = (*json_adapter.MockJsonAdapter)(nil)

func TestDataPlane_StartJob(t *testing.T) {
	t.Run("successful start job", func(t *testing.T) {
		jsonAdapter := &json_adapter.MockJsonAdapter{}
		jsonAdapter.MarshalMethod.ReturnValue = []byte(`{"id":"service-1"}`)

		httpAdapter := &http_adapter.MockHttpAdapter{}

		dataPlane := &DataPlane{
			jsonAdapter: jsonAdapter,
			httpAdapter: httpAdapter,
		}

		newService := service.Service{
			ID: "service-1",
		}

		err := dataPlane.StartJob(newService)

		if err != nil {
			t.Fatalf("expected no error, got: %v", err)
		}

		if !httpAdapter.PostMethod.Called {
			t.Fatal("expected HTTP Post to be called")
		}

		input := httpAdapter.PostMethod.Inputs[0]

		if input.ContentType != "application/json" {
			t.Errorf("expected application/json, got %s", input.ContentType)
		}

		if string(input.Body) != `{"id":"service-1"}` {
			t.Errorf("unexpected POST body: %s", input.Body)
		}

		if !jsonAdapter.MarshalMethod.Called {
			t.Fatal("expected JSON Marshal to be called")
		}

		if !reflect.DeepEqual(jsonAdapter.MarshalMethod.Inputs[0], newService) {
			t.Error("expected Marshal to receive the new service")
		}
	})

	t.Run("JSON marshal error", func(t *testing.T) {
		expectedErr := errors.New("marshal failed")

		jsonAdapter := &json_adapter.MockJsonAdapter{}
		jsonAdapter.MarshalMethod.Err = expectedErr

		httpAdapter := &http_adapter.MockHttpAdapter{}

		dataPlane := &DataPlane{
			jsonAdapter: jsonAdapter,
			httpAdapter: httpAdapter,
		}

		err := dataPlane.StartJob(service.Service{})

		if !errors.Is(err, expectedErr) {
			t.Errorf("expected error %v, got %v", expectedErr, err)
		}

		if httpAdapter.PostMethod.Called {
			t.Error("HTTP Post should not be called after marshal failure")
		}
	})

	t.Run("HTTP post error", func(t *testing.T) {
		expectedErr := errors.New("HTTP request failed")

		jsonAdapter := &json_adapter.MockJsonAdapter{}
		jsonAdapter.MarshalMethod.ReturnValue = []byte(`{"id":"service-1"}`)

		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.PostMethod.Err = expectedErr

		dataPlane := &DataPlane{
			jsonAdapter: jsonAdapter,
			httpAdapter: httpAdapter,
		}

		err := dataPlane.StartJob(service.Service{})

		if !errors.Is(err, expectedErr) {
			t.Errorf("expected error %v, got %v", expectedErr, err)
		}

		if !httpAdapter.PostMethod.Called {
			t.Error("expected HTTP Post to be called")
		}
	})
}

func TestDataPlane_GetJobLogs(t *testing.T) {
	tests := []struct {
		name           string
		httpResponse   application.HttpResponse
		httpError      error
		jsonError      error
		expectError    bool
		expectHTTPCall bool
	}{
		{
			name: "successful GET request",
			httpResponse: application.HttpResponse{
				StatusCode: 200,
				Body:       []byte(`{"stdout":"Job started","stderr":""}`),
			},
			expectHTTPCall: true,
		},
		{
			name:           "HTTP request failure",
			httpError:      errors.New("connection refused"),
			expectError:    true,
			expectHTTPCall: true,
		},
		{
			name: "JSON unmarshalling failure",
			httpResponse: application.HttpResponse{
				StatusCode: 200,
				Body:       []byte(`invalid json`),
			},
			jsonError:      errors.New("invalid JSON"),
			expectError:    true,
			expectHTTPCall: true,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			httpMock := &http_adapter.MockHttpAdapter{}
			httpMock.GetMethod.ReturnValue = tt.httpResponse
			httpMock.GetMethod.Err = tt.httpError

			jsonMock := &json_adapter.MockJsonAdapter{}
			jsonMock.UnmarshalMethod.Err = tt.jsonError

			dp := &DataPlane{
				httpAdapter: httpMock,
				jsonAdapter: jsonMock,
			}

			_, err := dp.GetJobLogs("job-123")

			if (err != nil) != tt.expectError {
				t.Errorf("expected error %v, got %v", tt.expectError, err)
			}

			if httpMock.GetMethod.Called != tt.expectHTTPCall {
				t.Errorf("expected HTTP call %v, got %v",
					tt.expectHTTPCall, httpMock.GetMethod.Called)
			}

			if tt.expectHTTPCall {
				input := httpMock.GetMethod.Inputs[0]

				if input == "" {
					t.Error("expected a non-empty URL")
				}
			}
		})
	}
}

func TestDataPlane_GetJobResources(t *testing.T) {
	t.Run("successful resource retrieval", func(t *testing.T) {
		jsonAdapter := &json_adapter.MockJsonAdapter{
			Resource: resource.Resource{
				CPU:    2.5,
				Memory: 512,
			},
		}

		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
			StatusCode: 200,
			Body:       []byte(`{"CPU":2.5,"Memory":512}`),
		}

		dataPlane := &DataPlane{
			jsonAdapter: jsonAdapter,
			httpAdapter: httpAdapter,
		}

		result, err := dataPlane.GetJobResources("job-123")

		if err != nil {
			t.Fatalf("expected no error, got: %v", err)
		}

		if result.CPU != 2.5 {
			t.Errorf("expected CPU 2.5, got %v", result.CPU)
		}

		if result.Memory != 512 {
			t.Errorf("expected Memory 512, got %v", result.Memory)
		}

		if !httpAdapter.GetMethod.Called {
			t.Error("expected HTTP GET to be called")
		}

		if !jsonAdapter.UnmarshalMethod.Called {
			t.Error("expected JSON Unmarshal to be called")
		}

		expectedURL := globals.DataPlaneUrl + "/job_resources/job-123"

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

		result, err := dataPlane.GetJobResources("job-123")

		if err == nil {
			t.Fatal("expected error when HTTP GET fails")
		}

		if result != (resource.Resource{}) {
			t.Errorf("expected empty resource, got %+v", result)
		}

		if jsonAdapter.UnmarshalMethod.Called {
			t.Error("JSON Unmarshal should not be called when HTTP GET fails")
		}
	})

	t.Run("JSON unmarshal returns error", func(t *testing.T) {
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

		result, err := dataPlane.GetJobResources("job-123")

		if err == nil {
			t.Fatal("expected error when JSON unmarshalling fails")
		}

		if result != (resource.Resource{}) {
			t.Errorf("expected empty resource, got %+v", result)
		}

		if !jsonAdapter.UnmarshalMethod.Called {
			t.Error("expected JSON Unmarshal to be called")
		}
	})
}

func TestDataPlane_DeleteJob(t *testing.T) {
	t.Run("successful job deletion", func(t *testing.T) {
		httpAdapter := &http_adapter.MockHttpAdapter{}

		dataPlane := &DataPlane{
			httpAdapter: httpAdapter,
		}

		err := dataPlane.DeleteJob("job-123")

		if err != nil {
			t.Fatalf("expected no error, got: %v", err)
		}

		if !httpAdapter.DeleteMethod.Called {
			t.Fatal("expected HTTP DELETE to be called")
		}

		if httpAdapter.GetMethod.Called {
			t.Error("HTTP GET should not be called for job deletion")
		}

		expectedURL := globals.DataPlaneUrl + "/delete_job/job-123"

		if httpAdapter.DeleteMethod.Inputs[0] != expectedURL {
			t.Errorf("expected URL %q, got %q",
				expectedURL, httpAdapter.DeleteMethod.Inputs[0])
		}
	})

	t.Run("HTTP DELETE returns error", func(t *testing.T) {
		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.DeleteMethod.Err = errors.New("connection failed")

		dataPlane := &DataPlane{
			httpAdapter: httpAdapter,
		}

		err := dataPlane.DeleteJob("job-123")

		if err == nil {
			t.Fatal("expected error when HTTP DELETE fails")
		}

		if !httpAdapter.DeleteMethod.Called {
			t.Error("expected HTTP DELETE to be called")
		}

		if httpAdapter.GetMethod.Called {
			t.Error("HTTP GET should not be called for job deletion")
		}

		expectedURL := globals.DataPlaneUrl + "/delete_job/job-123"

		if httpAdapter.DeleteMethod.Inputs[0] != expectedURL {
			t.Errorf("expected URL %q, got %q",
				expectedURL, httpAdapter.DeleteMethod.Inputs[0])
		}
	})
}

func TestDataPlane_GetAllJobs(t *testing.T) {
	t.Run("successful retrieval of multiple jobs", func(t *testing.T) {
		expectedJobs := []service.Service{
			{ID: "job-1", Name: "service-one"},
			{ID: "job-2", Name: "service-two"},
		}

		jsonAdapter := &json_adapter.MockJsonAdapter{
			Services: expectedJobs,
		}

		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
			StatusCode: 200,
			Body:       []byte(`[{"ID":"job-1"},{"ID":"job-2"}]`),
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

		if !httpAdapter.GetMethod.Called {
			t.Error("expected HTTP GET to be called")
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

	t.Run("successful retrieval of empty job list", func(t *testing.T) {
		jsonAdapter := &json_adapter.MockJsonAdapter{
			Services: []service.Service{},
		}

		httpAdapter := &http_adapter.MockHttpAdapter{}
		httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
			StatusCode: 200,
			Body:       []byte("[]"),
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

func TestDataPlane_GetJobLogsUnmarshalInput(t *testing.T) {
	jsonAdapter := &json_adapter.MockJsonAdapter{}
	httpAdapter := &http_adapter.MockHttpAdapter{}
	httpAdapter.GetMethod.ReturnValue = application.HttpResponse{
		StatusCode: 200,
		Body:       []byte(`{"stdout":"Job started","stderr":""}`),
	}

	dataPlane := &DataPlane{
		httpAdapter: httpAdapter,
		jsonAdapter: jsonAdapter,
	}

	_, _ = dataPlane.GetJobLogs("job-123")

	if !jsonAdapter.UnmarshalMethod.Called {
		t.Fatal("expected UnmarshalMethod to be called")
	}

	input := jsonAdapter.UnmarshalMethod.Inputs[0]

	if !reflect.DeepEqual(input.Data, httpAdapter.GetMethod.ReturnValue.Body) {
		t.Errorf("expected unmarshal data %q, got %q",
			httpAdapter.GetMethod.ReturnValue.Body, input.Data)
	}

	if input.Target == nil {
		t.Error("expected Unmarshal target to be provided")
	}
}

func TestDataPlane_StartJobPostInput(t *testing.T) {
	jsonAdapter := &json_adapter.MockJsonAdapter{}
	jsonAdapter.MarshalMethod.ReturnValue = []byte(`{"id":"service-1"}`)

	httpAdapter := &http_adapter.MockHttpAdapter{}

	dataPlane := &DataPlane{
		jsonAdapter: jsonAdapter,
		httpAdapter: httpAdapter,
	}

	_ = dataPlane.StartJob(service.Service{ID: "service-1"})

	if !httpAdapter.PostMethod.Called {
		t.Fatal("expected PostMethod to be called")
	}

	input := httpAdapter.PostMethod.Inputs[0]

	if input.URL != globals.DataPlaneUrl {
		t.Errorf("unexpected POST URL: got %q, want %q",
			input.URL, globals.DataPlaneUrl)
	}

	if input.ContentType != "application/json" {
		t.Errorf("unexpected content type: %s", input.ContentType)
	}

	if !strings.Contains(string(input.Body), "service-1") {
		t.Errorf("expected body to contain service-1, got %s", input.Body)
	}
}
