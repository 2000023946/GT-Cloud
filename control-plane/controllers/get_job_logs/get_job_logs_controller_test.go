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

	t.Run("app returns error response - serializes error payload", func(t *testing.T) {
		mockApp := &app.MockApp{}
		expected := get_job_logs.GetJobLogsResponse{
			IsError: true,
			Message: "logs not found",
		}
		mockApp.GetJobLogsMock.ReturnValue = expected

		mux := http.NewServeMux()
		mux.HandleFunc("GET /jobs/{id}/logs", func(w http.ResponseWriter, r *http.Request) {
			GetJobLogsController(mockApp, w, r)
		})

		req := httptest.NewRequest(http.MethodGet, "/jobs/missing-999/logs", nil)
		rec := httptest.NewRecorder()

		mux.ServeHTTP(rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}

		var got get_job_logs.GetJobLogsResponse
		if err := json.NewDecoder(rec.Body).Decode(&got); err != nil {
			t.Fatalf("failed to decode JSON response: %v", err)
		}

		if !reflect.DeepEqual(got, expected) {
			t.Errorf("expected response %+v, got %+v", expected, got)
		}
	})
}
