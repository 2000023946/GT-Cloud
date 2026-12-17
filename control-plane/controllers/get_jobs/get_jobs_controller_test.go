package get_jobs_controller

import (
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"reflect"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_jobs"
)

func TestGetJobs(t *testing.T) {
	t.Run("success - calls app.GetJobs and returns JSON response", func(t *testing.T) {
		mockApp := &app.MockApp{}
		expected := get_jobs.GetJobsResponse{
			IsError: false,
			Message: "",
		}
		mockApp.GetJobsMock.ReturnValue = expected

		req := httptest.NewRequest(http.MethodGet, "/jobs", nil)
		rec := httptest.NewRecorder()

		GetJobs(mockApp, rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}

		if !mockApp.GetJobsMock.Called || mockApp.GetJobsMock.CallCount != 1 {
			t.Fatalf("expected GetJobs called once, got count=%d", mockApp.GetJobsMock.CallCount)
		}

		if contentType := rec.Header().Get("Content-Type"); contentType != "application/json" {
			t.Errorf("expected Content-Type application/json, got %q", contentType)
		}

		var got get_jobs.GetJobsResponse
		if err := json.NewDecoder(rec.Body).Decode(&got); err != nil {
			t.Fatalf("failed to decode JSON response: %v", err)
		}

		if !reflect.DeepEqual(got, expected) {
			t.Errorf("expected response %+v, got %+v", expected, got)
		}
	})

	t.Run("error response - serializes error payload from app.GetJobs", func(t *testing.T) {
		mockApp := &app.MockApp{}
		expected := get_jobs.GetJobsResponse{
			IsError: true,
			Message: "failed to fetch jobs",
		}
		mockApp.GetJobsMock.ReturnValue = expected

		req := httptest.NewRequest(http.MethodGet, "/jobs", nil)
		rec := httptest.NewRecorder()

		GetJobs(mockApp, rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}

		var got get_jobs.GetJobsResponse
		if err := json.NewDecoder(rec.Body).Decode(&got); err != nil {
			t.Fatalf("failed to decode JSON response: %v", err)
		}

		if !reflect.DeepEqual(got, expected) {
			t.Errorf("expected response %+v, got %+v", expected, got)
		}
	})
}
