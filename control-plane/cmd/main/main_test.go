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
		method string
		path   string
		called *bool
	}{
		{http.MethodPost, "/jobs", &mockController.StartJobMock.Called},
		{http.MethodDelete, "/jobs/123", &mockController.StopJobMock.Called},
		{http.MethodDelete, "/jobs/", &mockController.StopJobMock.Called},
		{http.MethodGet, "/jobs", &mockController.GetJobsMock.Called},
		{http.MethodGet, "/jobs/123/logs", &mockController.GetJobLogsMock.Called},
		{http.MethodGet, "/jobs/123/resources", &mockController.GetJobResourcesMock.Called},
	}

	for _, tc := range tests {
		req := httptest.NewRequest(tc.method, tc.path, nil)
		rec := httptest.NewRecorder()
		mux.ServeHTTP(rec, req)

		if !*tc.called {
			t.Errorf("expected %s %s to call controller method", tc.method, tc.path)
		}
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
