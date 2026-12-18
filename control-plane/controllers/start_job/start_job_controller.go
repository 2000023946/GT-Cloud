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
	println("\n========== START JOB REQUEST ==========")
	println("[StartJob] Content-Type:", r.Header.Get("Content-Type"))

	if err := r.ParseMultipartForm(maxMemory); err != nil {
		println("[StartJob] Failed to parse multipart form:", err.Error())
		http.Error(w, "request must be multipart/form-data", http.StatusBadRequest)
		return
	}

	println("\n[StartJob] Multipart form fields:")
	for key, values := range r.MultipartForm.Value {
		for _, value := range values {
			println("[StartJob]", key, "=", value)
		}
	}

	println("\n[StartJob] Uploaded files:")
	for key, headers := range r.MultipartForm.File {
		for _, header := range headers {
			println("[StartJob] Field:", key)
			println("[StartJob] Filename:", header.Filename)
			println("[StartJob] Size:", header.Size)
		}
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

	println("\n[StartJob] Parsed request:")
	println("[StartJob] Name:", req.Name)
	println("[StartJob] StartCommand:", req.StartCommand)
	println("[StartJob] CPU:", req.CpuResource)
	println("[StartJob] Memory:", req.MemoryResource)
	println("[StartJob] CodeFile present:", req.CodeFile != nil)

	response, err := app.StartJob(req)
	if err != nil {
		println("[StartJob] Application error:", err.Error())
		http.Error(w, "failed to start job", http.StatusInternalServerError)
		return
	}

	println("[StartJob] Application response received")
	println("=======================================\n")

	w.Header().Set("Content-Type", "application/json")
	_ = json.NewEncoder(w).Encode(response)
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
