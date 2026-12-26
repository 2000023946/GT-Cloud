package start_job_controller

import (
	"bytes"
	"encoding/json"
	"errors"
	"io"
	"mime/multipart"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/start_job"
)

// newMultipartRequest adds a code_file named main.py when fileContent is not nil
func newMultipartRequest(t *testing.T, fields map[string]string, fileContent []byte) *http.Request {
	t.Helper()

	var body bytes.Buffer
	writer := multipart.NewWriter(&body)

	for key, value := range fields {
		if err := writer.WriteField(key, value); err != nil {
			t.Fatalf("failed to write field %s: %v", key, err)
		}
	}

	if fileContent != nil {
		part, err := writer.CreateFormFile("code_file", "main.py")
		if err != nil {
			t.Fatalf("failed to create form file: %v", err)
		}
		if _, err := part.Write(fileContent); err != nil {
			t.Fatalf("failed to write file content: %v", err)
		}
	}

	if err := writer.Close(); err != nil {
		t.Fatalf("failed to close multipart writer: %v", err)
	}

	req := httptest.NewRequest(http.MethodPost, "/jobs", &body)
	req.Header.Set("Content-Type", writer.FormDataContentType())
	return req
}

func validFields() map[string]string {
	return map[string]string{
		"name":            "prime-service",
		"start_command":   "python3 main.py",
		"cpu_resource":    "2",
		"memory_resource": "512",
	}
}

func TestStartJob(t *testing.T) {
	t.Run("success - maps form fields and file to StartJobRequest and returns JSON", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.StartJobMock.ReturnValue = start_job.StartJobResponseSuccess()

		req := newMultipartRequest(t, validFields(), []byte("print('hi')"))
		rec := httptest.NewRecorder()

		StartJob(mockApp, rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}

		if !mockApp.StartJobMock.Called || mockApp.StartJobMock.CallCount != 1 {
			t.Fatalf("expected StartJob called once, got count=%d", mockApp.StartJobMock.CallCount)
		}

		got := mockApp.StartJobMock.Inputs[0]
		if got.Name != "prime-service" {
			t.Errorf("expected Name %q, got %q", "prime-service", got.Name)
		}
		if got.StartCommand != "python3 main.py" {
			t.Errorf("expected StartCommand %q, got %q", "python3 main.py", got.StartCommand)
		}
		if got.CpuResource != 2 {
			t.Errorf("expected CpuResource 2, got %d", got.CpuResource)
		}
		if got.MemoryResource != 512 {
			t.Errorf("expected MemoryResource 512, got %d", got.MemoryResource)
		}

		if got.CodeFile == nil {
			t.Fatalf("expected CodeFile to be set")
		}
		if got.CodeFile.Filename() != "main.py" {
			t.Errorf("expected Filename %q, got %q", "main.py", got.CodeFile.Filename())
		}
		if got.CodeFile.Size() != len("print('hi')") {
			t.Errorf("expected Size %d, got %d", len("print('hi')"), got.CodeFile.Size())
		}

		opened, err := got.CodeFile.Open()
		if err != nil {
			t.Fatalf("failed to open uploaded file: %v", err)
		}
		defer opened.Close()

		content, err := io.ReadAll(opened)
		if err != nil {
			t.Fatalf("failed to read uploaded file: %v", err)
		}
		if string(content) != "print('hi')" {
			t.Errorf("expected file content %q, got %q", "print('hi')", content)
		}

		if contentType := rec.Header().Get("Content-Type"); contentType != "application/json" {
			t.Errorf("expected Content-Type application/json, got %q", contentType)
		}

		var resp start_job.StartJobResponse
		if err := json.NewDecoder(rec.Body).Decode(&resp); err != nil {
			t.Fatalf("failed to decode JSON response: %v", err)
		}
		if resp.IsError || resp.Message != "Job has successfully been started" {
			t.Errorf("unexpected response body: %+v", resp)
		}
	})

	t.Run("missing code_file - returns validation error with 400", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.StartJobMock.ReturnValue = start_job.StartJobResponseError(
			errors.New("Code File cannot be empty"),
			start_job.StartJobValidationFailed,
		)

		req := newMultipartRequest(t, validFields(), nil)
		rec := httptest.NewRecorder()

		StartJob(mockApp, rec, req)

		if rec.Code != http.StatusBadRequest {
			t.Fatalf("expected status %d, got %d", http.StatusBadRequest, rec.Code)
		}
		if mockApp.StartJobMock.CallCount != 1 {
			t.Fatalf("expected StartJob called once, got count=%d", mockApp.StartJobMock.CallCount)
		}
		if mockApp.StartJobMock.Inputs[0].CodeFile != nil {
			t.Errorf("expected CodeFile to be nil, got %#v", mockApp.StartJobMock.Inputs[0].CodeFile)
		}

		var resp start_job.StartJobResponse
		if err := json.NewDecoder(rec.Body).Decode(&resp); err != nil {
			t.Fatalf("failed to decode JSON response: %v", err)
		}
		if !resp.IsError || resp.Message != "Code File cannot be empty" {
			t.Errorf("unexpected error response: %+v", resp)
		}
		if resp.ErrorType != start_job.StartJobValidationFailed {
			t.Errorf("expected error type %q, got %q", start_job.StartJobValidationFailed, resp.ErrorType)
		}
	})

	t.Run("missing resource fields - default to 0 and are left to the use case", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.StartJobMock.ReturnValue = start_job.StartJobResponseError(
			errors.New("invalid resource"),
			start_job.StartJobResourceCreationFailed,
		)

		fields := validFields()
		delete(fields, "cpu_resource")
		delete(fields, "memory_resource")

		req := newMultipartRequest(t, fields, []byte("x"))
		rec := httptest.NewRecorder()

		StartJob(mockApp, rec, req)

		if rec.Code != http.StatusBadRequest {
			t.Fatalf("expected status %d, got %d", http.StatusBadRequest, rec.Code)
		}

		if mockApp.StartJobMock.CallCount != 1 {
			t.Fatalf("expected StartJob called once, got count=%d", mockApp.StartJobMock.CallCount)
		}

		got := mockApp.StartJobMock.Inputs[0]
		if got.CpuResource != 0 || got.MemoryResource != 0 {
			t.Errorf("expected resources 0/0, got %d/%d", got.CpuResource, got.MemoryResource)
		}
	})

	t.Run("non-multipart body - returns 400 and does not call app.StartJob", func(t *testing.T) {
		mockApp := &app.MockApp{}

		req := httptest.NewRequest(http.MethodPost, "/jobs", strings.NewReader(`{"name":"x"}`))
		req.Header.Set("Content-Type", "application/json")
		rec := httptest.NewRecorder()

		StartJob(mockApp, rec, req)

		if rec.Code != http.StatusBadRequest {
			t.Fatalf("expected status %d, got %d", http.StatusBadRequest, rec.Code)
		}
		if mockApp.StartJobMock.Called {
			t.Errorf("expected StartJob not to be called for a non-multipart body")
		}
	})

	for _, field := range []string{"cpu_resource", "memory_resource"} {
		t.Run("non-integer "+field+" - returns 400 and does not call app.StartJob", func(t *testing.T) {
			mockApp := &app.MockApp{}

			fields := validFields()
			fields[field] = "two"

			req := newMultipartRequest(t, fields, []byte("x"))
			rec := httptest.NewRecorder()

			StartJob(mockApp, rec, req)

			if rec.Code != http.StatusBadRequest {
				t.Fatalf("expected status %d, got %d", http.StatusBadRequest, rec.Code)
			}
			if !strings.Contains(rec.Body.String(), field+" must be an integer") {
				t.Errorf("expected error mentioning %s, got %q", field, rec.Body.String())
			}
			if mockApp.StartJobMock.Called {
				t.Errorf("expected StartJob not to be called when %s is invalid", field)
			}
		})
	}

	t.Run("code repository error - responds 500", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.StartJobMock.ReturnValue = start_job.StartJobResponseError(
			errors.New("code save failed"),
			start_job.StartJobCodeSaveFailed,
		)

		req := newMultipartRequest(t, validFields(), []byte("x"))
		rec := httptest.NewRecorder()

		StartJob(mockApp, rec, req)

		if rec.Code != http.StatusInternalServerError {
			t.Fatalf("expected status %d, got %d", http.StatusInternalServerError, rec.Code)
		}
	})

	t.Run("service repository error - responds 500", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.StartJobMock.ReturnValue = start_job.StartJobResponseError(
			errors.New("service creation failed"),
			start_job.StartJobServiceCreationFailed,
		)

		req := newMultipartRequest(t, validFields(), []byte("x"))
		rec := httptest.NewRecorder()

		StartJob(mockApp, rec, req)

		if rec.Code != http.StatusInternalServerError {
			t.Fatalf("expected status %d, got %d", http.StatusInternalServerError, rec.Code)
		}
	})

	t.Run("data plane error - responds 500", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.StartJobMock.ReturnValue = start_job.StartJobResponseError(
			errors.New("data plane failed"),
			start_job.StartJobDataPlaneFailed,
		)

		req := newMultipartRequest(t, validFields(), []byte("x"))
		rec := httptest.NewRecorder()

		StartJob(mockApp, rec, req)

		if rec.Code != http.StatusInternalServerError {
			t.Fatalf("expected status %d, got %d", http.StatusInternalServerError, rec.Code)
		}
	})

	t.Run("data plane rejected - responds 400", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.StartJobMock.ReturnValue = start_job.StartJobResponseError(
			errors.New("data plane request failed: HTTP 400: bad job"),
			start_job.StartJobDataPlaneRejected,
		)

		req := newMultipartRequest(t, validFields(), []byte("x"))
		rec := httptest.NewRecorder()

		StartJob(mockApp, rec, req)

		if rec.Code != http.StatusBadRequest {
			t.Fatalf("expected status %d, got %d", http.StatusBadRequest, rec.Code)
		}
	})

	t.Run("app returns unexpected error - responds 500", func(t *testing.T) {
		mockApp := &app.MockApp{}
		mockApp.StartJobMock.Err = errors.New("unexpected failure")

		req := newMultipartRequest(t, validFields(), []byte("x"))
		rec := httptest.NewRecorder()

		StartJob(mockApp, rec, req)

		if rec.Code != http.StatusInternalServerError {
			t.Fatalf("expected status %d, got %d", http.StatusInternalServerError, rec.Code)
		}
		if mockApp.StartJobMock.CallCount != 1 {
			t.Errorf("expected StartJob called once, got count=%d", mockApp.StartJobMock.CallCount)
		}
	})
}
