package clean_controller

import (
	"encoding/json"
	"net/http"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
)

type CleanResponse struct {
	IsError bool   `json:"is_error"`
	Message string `json:"message"`
}

func CleanController(app app.IApp, w http.ResponseWriter, r *http.Request) {
	err := app.Reset()

	w.Header().Set("Content-Type", "application/json")

	if err != nil {
		w.WriteHeader(http.StatusInternalServerError)
		_ = json.NewEncoder(w).Encode(CleanResponse{
			IsError: true,
			Message: err.Error(),
		})
		return
	}

	w.WriteHeader(http.StatusOK)
	_ = json.NewEncoder(w).Encode(CleanResponse{
		IsError: false,
		Message: "Successfully cleared all job data",
	})
}
