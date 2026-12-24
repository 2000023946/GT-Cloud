package start_job_controller

import (
	"encoding/json"
	"errors"
	"net/http"
	"strconv"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/start_job"
	file "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/file/real"
)

// max bytes of the multipart form kept in memory, the rest goes to temp files
const maxMemory = 32 << 20

func StartJob(app app.IApp, w http.ResponseWriter, r *http.Request) {
	if err := r.ParseMultipartForm(maxMemory); err != nil {
		http.Error(w, "request must be multipart/form-data", http.StatusBadRequest)
		return
	}

	cpu, err := parseIntField(r, "cpu_resource")
	if err != nil {
		http.Error(w, err.Error(), http.StatusBadRequest)
		return
	}

	memory, err := parseIntField(r, "memory_resource")
	if err != nil {
		http.Error(w, err.Error(), http.StatusBadRequest)
		return
	}

	req := start_job.StartJobRequest{
		Name:           r.FormValue("name"),
		StartCommand:   r.FormValue("start_command"),
		CpuResource:    cpu,
		MemoryResource: memory,
	}

	if headers := r.MultipartForm.File["code_file"]; len(headers) > 0 {
		req.CodeFile = &file.File{File: headers[0]}
	}

	response, err := app.StartJob(req)
	if err != nil {
		http.Error(w, "failed to start job", http.StatusInternalServerError)
		return
	}

	w.Header().Set("Content-Type", "application/json")

	status := http.StatusOK
	if response.IsError {
		status = startJobErrorStatus(response.ErrorType)
	}

	w.WriteHeader(status)
	_ = json.NewEncoder(w).Encode(response)
}

func startJobErrorStatus(errorType start_job.StartJobErrorType) int {
	switch errorType {
	case start_job.StartJobValidationFailed,
		start_job.StartJobResourceCreationFailed:
		return http.StatusBadRequest

	case start_job.StartJobCodeSaveFailed,
		start_job.StartJobServiceCreationFailed,
		start_job.StartJobDataPlaneFailed:
		return http.StatusInternalServerError

	default:
		return http.StatusInternalServerError
	}
}

// parseIntField returns 0 for an empty field and leaves the validation to the use case
func parseIntField(r *http.Request, key string) (int, error) {
	raw := r.FormValue(key)
	if raw == "" {
		return 0, nil
	}

	value, err := strconv.Atoi(raw)
	if err != nil {
		return 0, errors.New(key + " must be an integer")
	}

	return value, nil
}
