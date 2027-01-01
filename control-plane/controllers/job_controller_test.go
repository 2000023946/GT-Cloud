package controllers

import (
	"bytes"
	"mime/multipart"
	"net/http"
	"net/http/httptest"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_resources"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_jobs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/start_job"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/stop_job"
)

func TestJobController(t *testing.T) {
	t.Run("StartJob delegates to start_job_controller", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.StartJobMock.ReturnValue = start_job.StartJobResponseSuccess()
		controller := NewJobController(mockApp)

		var body bytes.Buffer
		writer := multipart.NewWriter(&body)
		if err := writer.WriteField("name", "job-0"); err != nil {
			t.Fatalf("failed to write field: %v", err)
		}
		if err := writer.Close(); err != nil {
			t.Fatalf("failed to close multipart writer: %v", err)
		}

		mux := http.NewServeMux()
		mux.HandleFunc("POST /jobs", controller.StartJob)

		req := httptest.NewRequest(http.MethodPost, "/jobs", &body)
		req.Header.Set("Content-Type", writer.FormDataContentType())
		rec := httptest.NewRecorder()
		mux.ServeHTTP(rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}
		if mockApp.StartJobMock.CallCount != 1 || mockApp.StartJobMock.Inputs[0].Name != "job-0" {
			t.Errorf("expected StartJob called once with job-0, got count=%d inputs=%+v",
				mockApp.StartJobMock.CallCount, mockApp.StartJobMock.Inputs)
		}
	})

	t.Run("StopJob delegates to stop_job_controller", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.StopJobMock.ReturnValue = stop_job.StopJobResponseSuccess()
		controller := NewJobController(mockApp)

		mux := http.NewServeMux()
		mux.HandleFunc("DELETE /jobs/{id}", controller.StopJob)

		req := httptest.NewRequest(http.MethodDelete, "/jobs/job-1", nil)
		rec := httptest.NewRecorder()
		mux.ServeHTTP(rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}
		if mockApp.StopJobMock.CallCount != 1 || mockApp.StopJobMock.Inputs[0].JobID != "job-1" {
			t.Errorf("expected StopJob called once with job-1, got count=%d inputs=%+v",
				mockApp.StopJobMock.CallCount, mockApp.StopJobMock.Inputs)
		}
	})

	t.Run("GetJobs delegates to get_jobs_controller", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.GetJobsMock.ReturnValue = get_jobs.GetJobsResponse{
			IsError: false,
			Jobs:    []get_jobs.JobDto{},
		}
		controller := NewJobController(mockApp)

		mux := http.NewServeMux()
		mux.HandleFunc("GET /jobs", controller.GetJobs)

		req := httptest.NewRequest(http.MethodGet, "/jobs", nil)
		rec := httptest.NewRecorder()
		mux.ServeHTTP(rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}
		if mockApp.GetJobsMock.CallCount != 1 {
			t.Errorf("expected GetJobs called once, got count=%d", mockApp.GetJobsMock.CallCount)
		}
	})

	t.Run("GetJobLogs delegates to get_job_logs_controller", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.GetJobLogsMock.ReturnValue = get_job_logs.GetJobLogsResponse{IsError: false}
		controller := NewJobController(mockApp)

		mux := http.NewServeMux()
		mux.HandleFunc("GET /jobs/{id}/logs", controller.GetJobLogs)

		req := httptest.NewRequest(http.MethodGet, "/jobs/job-2/logs", nil)
		rec := httptest.NewRecorder()
		mux.ServeHTTP(rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}
		if mockApp.GetJobLogsMock.CallCount != 1 || mockApp.GetJobLogsMock.Inputs[0].JobId != "job-2" {
			t.Errorf("expected GetJobLogs called once with job-2, got count=%d inputs=%+v",
				mockApp.GetJobLogsMock.CallCount, mockApp.GetJobLogsMock.Inputs)
		}
	})

	t.Run("GetJobResources delegates to get_job_resources_controller", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.GetJobResourcesMock.ReturnValue = get_job_resources.GetJobResourcesResponse{IsError: false}
		controller := NewJobController(mockApp)

		mux := http.NewServeMux()
		mux.HandleFunc("GET /jobs/{id}/resources", controller.GetJobResources)

		req := httptest.NewRequest(http.MethodGet, "/jobs/job-3/resources", nil)
		rec := httptest.NewRecorder()
		mux.ServeHTTP(rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}
		if mockApp.GetJobResourcesMock.CallCount != 1 || mockApp.GetJobResourcesMock.Inputs[0].JobId != "job-3" {
			t.Errorf("expected GetJobResources called once with job-3, got count=%d inputs=%+v",
				mockApp.GetJobResourcesMock.CallCount, mockApp.GetJobResourcesMock.Inputs)
		}
	})

	t.Run("Clean delegates to clean_controller", func(t *testing.T) {
		mockApp := &app.MockApp{}
		controller := NewJobController(mockApp)

		mux := http.NewServeMux()
		mux.HandleFunc("DELETE /reset", controller.Clean)

		req := httptest.NewRequest(http.MethodDelete, "/reset", nil)
		rec := httptest.NewRecorder()
		mux.ServeHTTP(rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}

		if !mockApp.CleanMock.Called || mockApp.CleanMock.CallCount != 1 {
			t.Errorf("expected Reset called once, got count=%d", mockApp.CleanMock.CallCount)
		}
	})
}
