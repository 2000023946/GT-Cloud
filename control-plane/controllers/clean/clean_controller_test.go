package clean_controller

import (
	"encoding/json"
	"errors"
	"net/http"
	"net/http/httptest"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
)

func TestCleanController(t *testing.T) {
	t.Run("success - returns 200 and success response", func(t *testing.T) {
		mockApp := &app.MockApp{}

		req := httptest.NewRequest(http.MethodDelete, "/reset", nil)
		rec := httptest.NewRecorder()

		CleanController(mockApp, rec, req)

		if rec.Code != http.StatusOK {
			t.Fatalf("expected status %d, got %d", http.StatusOK, rec.Code)
		}

		if !mockApp.CleanMock.Called || mockApp.CleanMock.CallCount != 1 {
			t.Fatalf("expected Reset called once, got count=%d", mockApp.CleanMock.CallCount)
		}

		if contentType := rec.Header().Get("Content-Type"); contentType != "application/json" {
			t.Errorf("expected Content-Type application/json, got %q", contentType)
		}

		var got CleanResponse

		if err := json.NewDecoder(rec.Body).Decode(&got); err != nil {
			t.Fatalf("failed to decode JSON response: %v", err)
		}

		expected := CleanResponse{
			IsError: false,
			Message: "Successfully cleared all job data",
		}

		if got != expected {
			t.Errorf("expected response %+v, got %+v", expected, got)
		}
	})

	t.Run("error - returns 500 and error response", func(t *testing.T) {
		mockApp := &app.MockApp{}
		expectedErr := errors.New("cleanup failed")
		mockApp.CleanMock.Err = expectedErr

		req := httptest.NewRequest(http.MethodDelete, "/reset", nil)
		rec := httptest.NewRecorder()

		CleanController(mockApp, rec, req)

		if rec.Code != http.StatusInternalServerError {
			t.Fatalf(
				"expected status %d, got %d",
				http.StatusInternalServerError,
				rec.Code,
			)
		}

		if !mockApp.CleanMock.Called || mockApp.CleanMock.CallCount != 1 {
			t.Fatalf("expected Reset called once, got count=%d", mockApp.CleanMock.CallCount)
		}

		if contentType := rec.Header().Get("Content-Type"); contentType != "application/json" {
			t.Errorf("expected Content-Type application/json, got %q", contentType)
		}

		var got CleanResponse

		if err := json.NewDecoder(rec.Body).Decode(&got); err != nil {
			t.Fatalf("failed to decode JSON response: %v", err)
		}

		expected := CleanResponse{
			IsError: true,
			Message: expectedErr.Error(),
		}

		if got != expected {
			t.Errorf("expected response %+v, got %+v", expected, got)
		}
	})
}
