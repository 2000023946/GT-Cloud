package get_jobs_controller

import (
	"encoding/json"
	"net/http"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
)

func GetJobs(app app.IApp, w http.ResponseWriter, r *http.Request) {

	response := app.GetJobs()

	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(response)

}
