package get_job_resources_controller

import (
	"encoding/json"
	"net/http"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_resources"
)

func GetJobResourcesController(app app.IApp, w http.ResponseWriter, r *http.Request) {
	jobID := r.PathValue("id")
	if jobID == "" {
		http.Error(w, "missing job id", http.StatusBadRequest)
		return
	}

	req := get_job_resources.GetJobResourcesRequest{
		JobId: jobID,
	}

	response := app.GetJobResources(req)

	w.Header().Set("Content-Type", "application/json")

	status := http.StatusOK
	if response.IsError {
		status = getJobResourcesErrorStatus(response.ErrorType)
	}

	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(response)
}

func getJobResourcesErrorStatus(errorType get_job_resources.GetJobResourcesErrorType) int {
	switch errorType {
	case get_job_resources.GetJobResourcesServiceRetrievalFailed,
		get_job_resources.GetJobResourcesDataPlaneFailed:
		return http.StatusInternalServerError

	default:
		return http.StatusInternalServerError
	}
}
