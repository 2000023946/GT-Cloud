package get_job_logs_controller

import (
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"reflect"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_logs"
)

func TestGetJobLogsController(t *testing.T) {
	t.Run("success - calls app.GetJobLogs with path id and returns JSON", func(t *testing.T) {
		mockApp := &app.MockApp{}
		expected := get_job_logs.GetJobLogsResponse{
			IsError: false,
			Stdout:  "Job started",
			Stderr:  "",
		}
		mockApp.GetJobLogsMock.ReturnValue = expected

		mux := http.NewServeMux()
		mux.HandleFunc("GET /jobs/{id}/logs", func(w http.ResponseWriter, r *http.Request) {
			GetJobLogsController(mockApp, w, r)
		})

		req := httptest.NewRequest(http.MethodGet, "/jobs/job-123/logs", nil)
		rec := httptest.NewRecorder()

		mux.ServeHTTP(rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}

		if !mockApp.GetJobLogsMock.Called || mockApp.GetJobLogsMock.CallCount != 1 {
			t.Fatalf("expected GetJobLogs called once, got count=%d", mockApp.GetJobLogsMock.CallCount)
		}

		if gotID := mockApp.GetJobLogsMock.Inputs[0].JobId; gotID != "job-123" {
			t.Errorf("expected JobId %q, got %q", "job-123", gotID)
		}

		if contentType := rec.Header().Get("Content-Type"); contentType != "application/json" {
			t.Errorf("expected Content-Type application/json, got %q", contentType)
		}

		var got get_job_logs.GetJobLogsResponse
		if err := json.NewDecoder(rec.Body).Decode(&got); err != nil {
			t.Fatalf("failed to decode JSON response: %v", err)
		}

		if !reflect.DeepEqual(got, expected) {
			t.Errorf("expected response %+v, got %+v", expected, got)
		}
	})

	t.Run("missing job id - returns 400 and does not call app.GetJobLogs", func(t *testing.T) {
		mockApp := &app.MockApp{}

		req := httptest.NewRequest(http.MethodGet, "/jobs//logs", nil)
		rec := httptest.NewRecorder()

		GetJobLogsController(mockApp, rec, req)

		if rec.Code != http.StatusBadRequest {
			t.Fatalf("expected status %d, got %d", http.StatusBadRequest, rec.Code)
		}

		if mockApp.GetJobLogsMock.Called {
			t.Errorf("expected GetJobLogs not to be called when job id is missing")
		}
	})

	t.Run("validation error - returns 400", func(t *testing.T) {
		expected := get_job_logs.GetJobLogsResponseError(
			"Job Id cannot be empty!",
			get_job_logs.GetJobLogsValidationFailed,
		)

		testGetJobLogsErrorResponse(t, expected, http.StatusBadRequest)
	})

	t.Run("job not found - returns 404", func(t *testing.T) {
		expected := get_job_logs.GetJobLogsResponseError(
			"Job not found!",
			get_job_logs.GetJobLogsJobNotFound,
		)

		testGetJobLogsErrorResponse(t, expected, http.StatusNotFound)
	})

	t.Run("data plane error - returns 500", func(t *testing.T) {
		expected := get_job_logs.GetJobLogsResponseError(
			"Job Logs could not be fetched!",
			get_job_logs.GetJobLogsDataPlaneFailed,
		)

		testGetJobLogsErrorResponse(t, expected, http.StatusInternalServerError)
	})

	t.Run("unknown error type - returns 500", func(t *testing.T) {
		expected := get_job_logs.GetJobLogsResponse{
			IsError:   true,
			Message:   "unknown error",
			ErrorType: get_job_logs.GetJobLogsErrorType("UNKNOWN"),
		}

		testGetJobLogsErrorResponse(t, expected, http.StatusInternalServerError)
	})
}

func testGetJobLogsErrorResponse(
	t *testing.T,
	expected get_job_logs.GetJobLogsResponse,
	expectedStatus int,
) {
	t.Helper()

	mockApp := &app.MockApp{}
	mockApp.GetJobLogsMock.ReturnValue = expected

	mux := http.NewServeMux()
	mux.HandleFunc("GET /jobs/{id}/logs", func(w http.ResponseWriter, r *http.Request) {
		GetJobLogsController(mockApp, w, r)
	})

	req := httptest.NewRequest(http.MethodGet, "/jobs/job-123/logs", nil)
	rec := httptest.NewRecorder()

	mux.ServeHTTP(rec, req)

	if rec.Code != expectedStatus {
		t.Fatalf("expected status %d, got %d", expectedStatus, rec.Code)
	}

	if !mockApp.GetJobLogsMock.Called || mockApp.GetJobLogsMock.CallCount != 1 {
		t.Fatalf("expected GetJobLogs called once, got count=%d", mockApp.GetJobLogsMock.CallCount)
	}

	if contentType := rec.Header().Get("Content-Type"); contentType != "application/json" {
		t.Errorf("expected Content-Type application/json, got %q", contentType)
	}

	var got get_job_logs.GetJobLogsResponse
	if err := json.NewDecoder(rec.Body).Decode(&got); err != nil {
		t.Fatalf("failed to decode JSON response: %v", err)
	}

	if !reflect.DeepEqual(got, expected) {
		t.Errorf("expected response %+v, got %+v", expected, got)
	}
}