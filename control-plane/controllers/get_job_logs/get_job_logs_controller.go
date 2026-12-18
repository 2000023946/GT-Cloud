package get_job_logs_controller

import (
	"encoding/json"
	"net/http"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_logs"
)

func GetJobLogsController(app app.IApp, w http.ResponseWriter, r *http.Request) {
	jobID := r.PathValue("id")
	if jobID == "" {
		http.Error(w, "missing job id", http.StatusBadRequest)
		return
	}
	req := get_job_logs.GetJobLogsRequest{
		JobId: jobID,
	}
	response := app.GetJobLogs(req)

	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(response)

}
