package http_adapter

import (
	"errors"
	"io"
	"net/http"
	"net/http/httptest"
	"strings"
	"testing"

	disk_manager "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/disk_manager/mock"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

var _ application.IDiskManager = (*disk_manager.MockDiskManager)(nil)

func TestHttpAdapter_Post(t *testing.T) {
	tests := []struct {
		name           string
		contentType    string
		requestBody    string
		responseBody   string
		status         int
		readErr        error
		expectError    bool
		expectedStatus int
		expectedBody   string
	}{
		{
			name:           "successful POST",
			contentType:    "application/json",
			requestBody:    `{"jobId":"job-123"}`,
			responseBody:   "success",
			status:         http.StatusOK,
			expectedStatus: http.StatusOK,
			expectedBody:   "success",
		},
		{
			name:           "HTTP server error",
			contentType:    "application/json",
			requestBody:    `{}`,
			responseBody:   "server error",
			status:         http.StatusInternalServerError,
			expectedStatus: http.StatusInternalServerError,
			expectedBody:   "server error",
		},
		{
			name:         "disk manager ReadAll error",
			contentType:  "application/json",
			requestBody:  `{}`,
			responseBody: "success",
			status:       http.StatusOK,
			readErr:      errors.New("failed to read response"),
			expectError:  true,
		},
		{
			name:           "empty response body",
			contentType:    "application/json",
			requestBody:    `{}`,
			responseBody:   "",
			status:         http.StatusOK,
			expectedStatus: http.StatusOK,
			expectedBody:   "",
		},
		{
			name:           "created response",
			contentType:    "application/json",
			requestBody:    `{"name":"test-job"}`,
			responseBody:   "created",
			status:         http.StatusCreated,
			expectedStatus: http.StatusCreated,
			expectedBody:   "created",
		},
		{
			name:           "bad request response",
			contentType:    "application/json",
			requestBody:    `{}`,
			responseBody:   "bad request",
			status:         http.StatusBadRequest,
			expectedStatus: http.StatusBadRequest,
			expectedBody:   "bad request",
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				if r.Method != http.MethodPost {
					t.Errorf("expected POST, got %s", r.Method)
				}

				if r.Header.Get("Content-Type") != tt.contentType {
					t.Errorf("expected content type %q, got %q",
						tt.contentType, r.Header.Get("Content-Type"))
				}

				body, err := io.ReadAll(r.Body)
				if err != nil {
					t.Errorf("failed to read request body: %v", err)
				}

				if string(body) != tt.requestBody {
					t.Errorf("expected request body %q, got %q",
						tt.requestBody, string(body))
				}

				w.WriteHeader(tt.status)
				_, _ = w.Write([]byte(tt.responseBody))
			}))
			defer server.Close()

			mockDiskManager := &disk_manager.MockDiskManager{}
			mockDiskManager.ReadMethod.Err = tt.readErr

			adapter := &HttpAdapter{
				diskManager: mockDiskManager,
			}

			response, err := adapter.Post(
				server.URL,
				tt.contentType,
				strings.NewReader(tt.requestBody),
			)

			if tt.expectError {
				if err == nil {
					t.Fatal("expected error, got nil")
				}
			} else {
				if err != nil {
					t.Fatalf("unexpected error: %v", err)
				}

				if response.StatusCode != tt.expectedStatus {
					t.Errorf("expected status %d, got %d",
						tt.expectedStatus, response.StatusCode)
				}

				if string(response.Body) != tt.expectedBody {
					t.Errorf("expected body %q, got %q",
						tt.expectedBody, string(response.Body))
				}
			}

			if !mockDiskManager.ReadMethod.Called {
				t.Error("expected ReadAll to be called")
			}

			if mockDiskManager.ReadMethod.CallCount != 1 {
				t.Errorf("expected ReadAll to be called once, got %d",
					mockDiskManager.ReadMethod.CallCount)
			}
		})
	}
}

func TestHttpAdapter_PostInvalidURL(t *testing.T) {
	mockDiskManager := &disk_manager.MockDiskManager{}

	adapter := &HttpAdapter{
		diskManager: mockDiskManager,
	}

	_, err := adapter.Post(
		"://invalid-url",
		"application/json",
		strings.NewReader("{}"),
	)

	if err == nil {
		t.Fatal("expected error for invalid URL")
	}

	if mockDiskManager.ReadMethod.Called {
		t.Error("expected ReadAll not to be called")
	}

	if mockDiskManager.ReadMethod.CallCount != 0 {
		t.Errorf("expected 0 ReadAll calls, got %d",
			mockDiskManager.ReadMethod.CallCount)
	}
}

func TestHttpAdapter_Get(t *testing.T) {
	tests := []struct {
		name           string
		responseBody   string
		status         int
		readErr        error
		expectError    bool
		expectedStatus int
		expectedBody   string
	}{
		{
			name:           "successful GET",
			responseBody:   `{"stdout":"hello","stderr":""}`,
			status:         http.StatusOK,
			expectedStatus: http.StatusOK,
			expectedBody:   `{"stdout":"hello","stderr":""}`,
		},
		{
			name:           "HTTP server error",
			responseBody:   "server error",
			status:         http.StatusInternalServerError,
			expectedStatus: http.StatusInternalServerError,
			expectedBody:   "server error",
		},
		{
			name:         "disk manager ReadAll error",
			responseBody: "success",
			status:       http.StatusOK,
			readErr:      errors.New("failed to read response"),
			expectError:  true,
		},
		{
			name:           "empty response body",
			responseBody:   "",
			status:         http.StatusOK,
			expectedStatus: http.StatusOK,
			expectedBody:   "",
		},
		{
			name:           "not found response",
			responseBody:   "job not found",
			status:         http.StatusNotFound,
			expectedStatus: http.StatusNotFound,
			expectedBody:   "job not found",
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				if r.Method != http.MethodGet {
					t.Errorf("expected GET, got %s", r.Method)
				}

				w.WriteHeader(tt.status)
				_, _ = w.Write([]byte(tt.responseBody))
			}))
			defer server.Close()

			mockDiskManager := &disk_manager.MockDiskManager{}
			mockDiskManager.ReadMethod.Err = tt.readErr

			adapter := &HttpAdapter{
				diskManager: mockDiskManager,
			}

			response, err := adapter.Get(server.URL)

			if tt.expectError {
				if err == nil {
					t.Fatal("expected error, got nil")
				}
			} else {
				if err != nil {
					t.Fatalf("unexpected error: %v", err)
				}

				if response.StatusCode != tt.expectedStatus {
					t.Errorf("expected status %d, got %d",
						tt.expectedStatus, response.StatusCode)
				}

				if string(response.Body) != tt.expectedBody {
					t.Errorf("expected body %q, got %q",
						tt.expectedBody, string(response.Body))
				}
			}

			if !mockDiskManager.ReadMethod.Called {
				t.Error("expected ReadAll to be called")
			}

			if mockDiskManager.ReadMethod.CallCount != 1 {
				t.Errorf("expected ReadAll to be called once, got %d",
					mockDiskManager.ReadMethod.CallCount)
			}
		})
	}
}

func TestHttpAdapter_GetInvalidURL(t *testing.T) {
	mockDiskManager := &disk_manager.MockDiskManager{}

	adapter := &HttpAdapter{
		diskManager: mockDiskManager,
	}

	_, err := adapter.Get("://invalid-url")

	if err == nil {
		t.Fatal("expected error for invalid URL")
	}

	if mockDiskManager.ReadMethod.Called {
		t.Error("expected ReadAll not to be called")
	}

	if mockDiskManager.ReadMethod.CallCount != 0 {
		t.Errorf("expected 0 ReadAll calls, got %d",
			mockDiskManager.ReadMethod.CallCount)
	}
}

func TestHttpAdapter_Delete(t *testing.T) {
	tests := []struct {
		name           string
		responseBody   string
		status         int
		readErr        error
		expectError    bool
		expectedStatus int
		expectedBody   string
	}{
		{
			name:           "successful DELETE",
			responseBody:   "job deleted",
			status:         http.StatusOK,
			expectedStatus: http.StatusOK,
			expectedBody:   "job deleted",
		},
		{
			name:           "HTTP server error",
			responseBody:   "server error",
			status:         http.StatusInternalServerError,
			expectedStatus: http.StatusInternalServerError,
			expectedBody:   "server error",
		},
		{
			name:         "disk manager ReadAll error",
			responseBody: "success",
			status:       http.StatusOK,
			readErr:      errors.New("failed to read response"),
			expectError:  true,
		},
		{
			name:           "empty response body",
			responseBody:   "",
			status:         http.StatusOK,
			expectedStatus: http.StatusOK,
			expectedBody:   "",
		},
		{
			name:           "not found response",
			responseBody:   "job not found",
			status:         http.StatusNotFound,
			expectedStatus: http.StatusNotFound,
			expectedBody:   "job not found",
		},
		{
			name:           "no content response",
			responseBody:   "",
			status:         http.StatusNoContent,
			expectedStatus: http.StatusNoContent,
			expectedBody:   "",
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				if r.Method != http.MethodDelete {
					t.Errorf("expected DELETE, got %s", r.Method)
				}

				w.WriteHeader(tt.status)
				_, _ = w.Write([]byte(tt.responseBody))
			}))
			defer server.Close()

			mockDiskManager := &disk_manager.MockDiskManager{}
			mockDiskManager.ReadMethod.Err = tt.readErr

			adapter := &HttpAdapter{
				diskManager: mockDiskManager,
			}

			response, err := adapter.Delete(server.URL)

			if tt.expectError {
				if err == nil {
					t.Fatal("expected error, got nil")
				}
			} else {
				if err != nil {
					t.Fatalf("unexpected error: %v", err)
				}

				if response.StatusCode != tt.expectedStatus {
					t.Errorf("expected status %d, got %d",
						tt.expectedStatus, response.StatusCode)
				}

				if string(response.Body) != tt.expectedBody {
					t.Errorf("expected body %q, got %q",
						tt.expectedBody, string(response.Body))
				}
			}

			if !mockDiskManager.ReadMethod.Called {
				t.Error("expected ReadAll to be called")
			}

			if mockDiskManager.ReadMethod.CallCount != 1 {
				t.Errorf("expected ReadAll to be called once, got %d",
					mockDiskManager.ReadMethod.CallCount)
			}
		})
	}
}
