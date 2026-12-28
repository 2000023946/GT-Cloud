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

	t.Run("data plane error - returns 500 with error payload", func(t *testing.T) {
		expected := get_jobs.GetJobsResponseError(
			"data plane unavailable",
			get_jobs.GetJobsDataPlaneFailed,
		)

		testGetJobsErrorResponse(t, expected)
	})

	t.Run("service synchronization error - returns 500 with error payload", func(t *testing.T) {
		expected := get_jobs.GetJobsResponseError(
			"service synchronization failed",
			get_jobs.GetJobsServiceSynchronizationFailed,
		)

		testGetJobsErrorResponse(t, expected)
	})

	t.Run("unknown error type - returns 500", func(t *testing.T) {
		expected := get_jobs.GetJobsResponse{
			IsError:   true,
			Message:   "unknown error",
			ErrorType: get_jobs.GetJobsErrorType("UNKNOWN"),
		}

		testGetJobsErrorResponse(t, expected)
	})
}

func testGetJobsErrorResponse(t *testing.T, expected get_jobs.GetJobsResponse) {
	t.Helper()

	mockApp := &app.MockApp{}
	mockApp.GetJobsMock.ReturnValue = expected

	req := httptest.NewRequest(http.MethodGet, "/jobs", nil)
	rec := httptest.NewRecorder()

	GetJobs(mockApp, rec, req)

	if rec.Code != http.StatusInternalServerError {
		t.Fatalf(
			"expected status %d, got %d",
			http.StatusInternalServerError,
			rec.Code,
		)
	}

	if !mockApp.GetJobsMock.Called || mockApp.GetJobsMock.CallCount != 1 {
		t.Fatalf(
			"expected GetJobs called once, got count=%d",
			mockApp.GetJobsMock.CallCount,
		)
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
}
