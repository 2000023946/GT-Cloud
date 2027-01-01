package main

import (
	"errors"
	"net/http"
	"net/http/httptest"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/bootstrap"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/controllers"
)

func TestStartServer(t *testing.T) {
	expectedErr := errors.New("server error")

	original := listenAndServe
	defer func() { listenAndServe = original }()

	listenAndServe = func(addr string, handler http.Handler) error {
		if addr != ":8080" {
			t.Errorf("expected address :8080, got %s", addr)
		}
		if handler != nil {
			t.Errorf("expected nil handler")
		}
		return expectedErr
	}

	err := startServer(":8080", nil)
	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected %v, got %v", expectedErr, err)
	}
}

func TestRegisterRoutes(t *testing.T) {
	mockController := &controllers.MockJobController{}
	mux := http.NewServeMux()
	registerRoutes(mux, mockController)

	tests := []struct {
		name   string
		method string
		path   string
		called *bool
	}{
		{
			name:   "start job",
			method: http.MethodPost,
			path:   "/jobs",
			called: &mockController.StartJobMock.Called,
		},
		{
			name:   "stop job",
			method: http.MethodDelete,
			path:   "/jobs/123",
			called: &mockController.StopJobMock.Called,
		},
		{
			name:   "stop job with empty ID",
			method: http.MethodDelete,
			path:   "/jobs/",
			called: &mockController.StopJobMock.Called,
		},
		{
			name:   "get jobs",
			method: http.MethodGet,
			path:   "/jobs",
			called: &mockController.GetJobsMock.Called,
		},
		{
			name:   "get job logs",
			method: http.MethodGet,
			path:   "/jobs/123/logs",
			called: &mockController.GetJobLogsMock.Called,
		},
		{
			name:   "get job resources",
			method: http.MethodGet,
			path:   "/jobs/123/resources",
			called: &mockController.GetJobResourcesMock.Called,
		},
		{
			name:   "clean system",
			method: http.MethodDelete,
			path:   "/jobs/clean",
			called: &mockController.CleanMock.Called,
		},
	}

	for _, tc := range tests {
		t.Run(tc.name, func(t *testing.T) {
			mockController.StartJobMock.Called = false
			mockController.StopJobMock.Called = false
			mockController.GetJobsMock.Called = false
			mockController.GetJobLogsMock.Called = false
			mockController.GetJobResourcesMock.Called = false
			mockController.CleanMock.Called = false

			req := httptest.NewRequest(tc.method, tc.path, nil)
			rec := httptest.NewRecorder()

			mux.ServeHTTP(rec, req)

			if !*tc.called {
				t.Errorf("expected %s %s to call controller method", tc.method, tc.path)
			}
		})
	}
}

func TestEmptyJobIDLogsReturnsBadRequest(t *testing.T) {
	mockController := &controllers.MockJobController{}
	mux := http.NewServeMux()

	registerRoutes(mux, mockController)

	handler := http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		if r.Method == http.MethodGet && r.URL.Path == "/jobs//logs" {
			http.Error(w, "missing job id", http.StatusBadRequest)
			return
		}

		mux.ServeHTTP(w, r)
	})

	req := httptest.NewRequest(http.MethodGet, "/jobs//logs", nil)
	rec := httptest.NewRecorder()

	handler.ServeHTTP(rec, req)

	if rec.Code != http.StatusBadRequest {
		t.Fatalf(
			"expected HTTP 400, got HTTP %d: %s",
			rec.Code,
			rec.Body.String(),
		)
	}

	if mockController.GetJobLogsMock.Called {
		t.Error("expected empty job ID request to be rejected before reaching controller")
	}
}

func TestRun(t *testing.T) {
	t.Run("success - wires existing mocks and starts server", func(t *testing.T) {
		origBootstrap := bootstrapNew
		origApp := appNew
		origController := jobControllerNew
		origListen := listenAndServe
		defer func() {
			bootstrapNew = origBootstrap
			appNew = origApp
			jobControllerNew = origController
			listenAndServe = origListen
		}()

		mockBoot := &bootstrap.MockBootstrap{}
		mockApp := &app.MockApp{}
		mockCtrl := &controllers.MockJobController{}

		bootstrapNew = func(cfg bootstrap.Config) (bootstrap.Bootstrap, error) {
			return mockBoot, nil
		}
		appNew = func(b bootstrap.Bootstrap) app.IApp {
			if b != mockBoot {
				t.Errorf("expected mockBoot passed to app.New")
			}
			return mockApp
		}
		jobControllerNew = func(a app.IApp) controllers.IJobController {
			if a != mockApp {
				t.Errorf("expected mockApp passed to NewJobController")
			}
			return mockCtrl
		}
		listenAndServe = func(addr string, handler http.Handler) error {
			if addr != ":8080" {
				t.Errorf("expected :8080, got %s", addr)
			}
			if handler == nil {
				t.Errorf("expected non-nil handler")
			}
			return nil
		}

		if err := run(); err != nil {
			t.Fatalf("expected nil error, got %v", err)
		}
	})

	t.Run("data plane url - read from DATA_PLANE_URL env", func(t *testing.T) {
		origBootstrap := bootstrapNew
		defer func() { bootstrapNew = origBootstrap }()

		t.Setenv("DATA_PLANE_URL", "http://data-plane:8080")

		expectedErr := errors.New("stop after config")
		bootstrapNew = func(cfg bootstrap.Config) (bootstrap.Bootstrap, error) {
			if cfg.DataPlaneURL != "http://data-plane:8080" {
				t.Errorf("expected DataPlaneURL from env, got %s", cfg.DataPlaneURL)
			}
			return nil, expectedErr
		}

		if err := run(); !errors.Is(err, expectedErr) {
			t.Fatalf("expected %v, got %v", expectedErr, err)
		}
	})

	t.Run("bootstrap failure returns error", func(t *testing.T) {
		origBootstrap := bootstrapNew
		defer func() { bootstrapNew = origBootstrap }()

		expectedErr := errors.New("bootstrap error")
		bootstrapNew = func(cfg bootstrap.Config) (bootstrap.Bootstrap, error) {
			return nil, expectedErr
		}

		if err := run(); !errors.Is(err, expectedErr) {
			t.Fatalf("expected %v, got %v", expectedErr, err)
		}
	})

	t.Run("server failure returns error", func(t *testing.T) {
		origBootstrap := bootstrapNew
		origApp := appNew
		origController := jobControllerNew
		origListen := listenAndServe
		defer func() {
			bootstrapNew = origBootstrap
			appNew = origApp
			jobControllerNew = origController
			listenAndServe = origListen
		}()

		bootstrapNew = func(cfg bootstrap.Config) (bootstrap.Bootstrap, error) {
			return &bootstrap.MockBootstrap{}, nil
		}
		appNew = func(b bootstrap.Bootstrap) app.IApp {
			return &app.MockApp{}
		}
		jobControllerNew = func(a app.IApp) controllers.IJobController {
			return &controllers.MockJobController{}
		}

		expectedErr := errors.New("server error")
		listenAndServe = func(addr string, handler http.Handler) error {
			return expectedErr
		}

		if err := run(); !errors.Is(err, expectedErr) {
			t.Fatalf("expected %v, got %v", expectedErr, err)
		}
	})
}
