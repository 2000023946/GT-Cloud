package stop_job_controller

import (
	"encoding/json"
	"net/http"
	"net/http/httptest"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/stop_job"
)

func TestStopJob(t *testing.T) {
	t.Run("success - calls app.StopJob with path id and returns JSON", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.StopJobMock.ReturnValue = stop_job.StopJobResponseSuccess()

		mux := http.NewServeMux()
		mux.HandleFunc("DELETE /jobs/{id}", func(w http.ResponseWriter, r *http.Request) {
			StopJob(mockApp, w, r)
		})

		req := httptest.NewRequest(http.MethodDelete, "/jobs/job-123", nil)
		rec := httptest.NewRecorder()

		mux.ServeHTTP(rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}

		if !mockApp.StopJobMock.Called || mockApp.StopJobMock.CallCount != 1 {
			t.Fatalf("expected StopJob called once, got count=%d", mockApp.StopJobMock.CallCount)
		}

		if gotID := mockApp.StopJobMock.Inputs[0].JobID; gotID != "job-123" {
			t.Errorf("expected JobID %q, got %q", "job-123", gotID)
		}

		if contentType := rec.Header().Get("Content-Type"); contentType != "application/json" {
			t.Errorf("expected Content-Type application/json, got %q", contentType)
		}

		var got stop_job.StopJobResponse
		if err := json.NewDecoder(rec.Body).Decode(&got); err != nil {
			t.Fatalf("failed to decode JSON response: %v", err)
		}

		if !got.IsSuccess || got.IsError || got.Message != "" {
			t.Errorf("unexpected response body: %+v", got)
		}
	})

	t.Run("missing job id - returns 400 and does not call app.StopJob", func(t *testing.T) {
		mockApp := &app.MockApp{}

		req := httptest.NewRequest(http.MethodDelete, "/jobs/", nil)
		rec := httptest.NewRecorder()

		StopJob(mockApp, rec, req)

		if rec.Code != http.StatusBadRequest {
			t.Fatalf("expected status %d, got %d", http.StatusBadRequest, rec.Code)
		}

		if mockApp.StopJobMock.Called {
			t.Errorf("expected StopJob not to be called when job id is missing")
		}
	})

	t.Run("app returns error response - serializes error payload", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.StopJobMock.ReturnValue = stop_job.StopJobResponseError("job not found")

		mux := http.NewServeMux()
		mux.HandleFunc("DELETE /jobs/{id}", func(w http.ResponseWriter, r *http.Request) {
			StopJob(mockApp, w, r)
		})

		req := httptest.NewRequest(http.MethodDelete, "/jobs/missing-999", nil)
		rec := httptest.NewRecorder()

		mux.ServeHTTP(rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}

		var got stop_job.StopJobResponse
		if err := json.NewDecoder(rec.Body).Decode(&got); err != nil {
			t.Fatalf("failed to decode JSON response: %v", err)
		}

		if got.IsSuccess || !got.IsError || got.Message != "job not found" {
			t.Errorf("unexpected error response: %+v", got)
		}
	})
}
