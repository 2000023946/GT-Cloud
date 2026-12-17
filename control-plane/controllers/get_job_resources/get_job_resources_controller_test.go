package get_job_resources_controller

import (
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"reflect"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_resources"
)

func TestGetJobResourcesController(t *testing.T) {
	t.Run("success - calls app.GetJobResources with path id and returns JSON", func(t *testing.T) {
		mockApp := &app.MockApp{}
		expected := get_job_resources.GetJobResourcesResponse{
			IsError: false,
		}
		mockApp.GetJobResourcesMock.ReturnValue = expected

		mux := http.NewServeMux()
		mux.HandleFunc("GET /jobs/{id}/resources", func(w http.ResponseWriter, r *http.Request) {
			GetJobResourcesController(mockApp, w, r)
		})

		req := httptest.NewRequest(http.MethodGet, "/jobs/job-123/resources", nil)
		rec := httptest.NewRecorder()

		mux.ServeHTTP(rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}

		if !mockApp.GetJobResourcesMock.Called || mockApp.GetJobResourcesMock.CallCount != 1 {
			t.Fatalf("expected GetJobResources called once, got count=%d", mockApp.GetJobResourcesMock.CallCount)
		}

		if gotID := mockApp.GetJobResourcesMock.Inputs[0].JobId; gotID != "job-123" {
			t.Errorf("expected JobId %q, got %q", "job-123", gotID)
		}

		if contentType := rec.Header().Get("Content-Type"); contentType != "application/json" {
			t.Errorf("expected Content-Type application/json, got %q", contentType)
		}

		var got get_job_resources.GetJobResourcesResponse
		if err := json.NewDecoder(rec.Body).Decode(&got); err != nil {
			t.Fatalf("failed to decode JSON response: %v", err)
		}

		if !reflect.DeepEqual(got, expected) {
			t.Errorf("expected response %+v, got %+v", expected, got)
		}
	})

	t.Run("missing job id - returns 400 and does not call app.GetJobResources", func(t *testing.T) {
		mockApp := &app.MockApp{}

		req := httptest.NewRequest(http.MethodGet, "/jobs//resources", nil)
		rec := httptest.NewRecorder()

		GetJobResourcesController(mockApp, rec, req)

		if rec.Code != http.StatusBadRequest {
			t.Fatalf("expected status %d, got %d", http.StatusBadRequest, rec.Code)
		}

		if mockApp.GetJobResourcesMock.Called {
			t.Errorf("expected GetJobResources not to be called when job id is missing")
		}
	})

	t.Run("app returns error response - serializes error payload", func(t *testing.T) {
		mockApp := &app.MockApp{}
		expected := get_job_resources.GetJobResourcesResponse{
			IsError: true,
			Message: "resources not found",
		}
		mockApp.GetJobResourcesMock.ReturnValue = expected

		mux := http.NewServeMux()
		mux.HandleFunc("GET /jobs/{id}/resources", func(w http.ResponseWriter, r *http.Request) {
			GetJobResourcesController(mockApp, w, r)
		})

		req := httptest.NewRequest(http.MethodGet, "/jobs/missing-999/resources", nil)
		rec := httptest.NewRecorder()

		mux.ServeHTTP(rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}

		var got get_job_resources.GetJobResourcesResponse
		if err := json.NewDecoder(rec.Body).Decode(&got); err != nil {
			t.Fatalf("failed to decode JSON response: %v", err)
		}

		if !reflect.DeepEqual(got, expected) {
			t.Errorf("expected response %+v, got %+v", expected, got)
		}
	})
}
