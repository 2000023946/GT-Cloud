package get_jobs_controller

import (
	"encoding/json"
	"net/http"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_jobs"
)

func GetJobs(app app.IApp, w http.ResponseWriter, r *http.Request) {
	response := app.GetJobs()

	w.Header().Set("Content-Type", "application/json")

	status := http.StatusOK
	if response.IsError {
		status = getJobsErrorStatus(response.ErrorType)
	}

	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(response)
}

func getJobsErrorStatus(errorType get_jobs.GetJobsErrorType) int {
	switch errorType {
	case get_jobs.GetJobsDataPlaneFailed,
		get_jobs.GetJobsServiceSynchronizationFailed:
		return http.StatusInternalServerError

	default:
		return http.StatusInternalServerError
	}
}
