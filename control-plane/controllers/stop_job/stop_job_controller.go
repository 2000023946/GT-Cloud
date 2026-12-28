package stop_job_controller

import (
	"encoding/json"
	"net/http"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/stop_job"
)

func StopJob(app app.IApp, w http.ResponseWriter, r *http.Request) {
	jobID := r.PathValue("id")
	if jobID == "" {
		http.Error(w, "missing job id", http.StatusBadRequest)
		return
	}

	req := stop_job.StopJobRequest{
		JobID: jobID,
	}

	response := app.StopJob(req)

	w.Header().Set("Content-Type", "application/json")

	status := http.StatusOK
	if response.IsError {
		status = stopJobErrorStatus(response.ErrorType)
	}

	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(response)
}

func stopJobErrorStatus(errorType stop_job.StopJobErrorType) int {
	switch errorType {
	case stop_job.StopJobNotFound:
		return http.StatusNotFound

	case stop_job.StopJobDataPlaneFailed,
		stop_job.StopJobServiceRetrievalFailed,
		stop_job.StopJobCodeDeletionFailed,
		stop_job.StopJobServiceDeletionFailed:
		return http.StatusInternalServerError

	default:
		return http.StatusInternalServerError
	}
}
