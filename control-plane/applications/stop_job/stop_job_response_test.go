package stop_job

import (
	"errors"
	"testing"
)

func TestStopJobResponseSuccess(t *testing.T) {
	response := StopJobResponseSuccess()

	if !response.IsSuccess {
		t.Errorf("expected IsSuccess to be true, got %t", response.IsSuccess)
	}

	if response.IsError {
		t.Errorf("expected IsError to be false, got %t", response.IsError)
	}

	if response.Message != "" {
		t.Errorf("expected Message to be empty, got %q", response.Message)
	}

	if response.ErrorType != "" {
		t.Errorf("expected ErrorType to be empty, got %q", response.ErrorType)
	}
}

func TestStopJobResponseError(t *testing.T) {
	expectedErr := errors.New("error")
	expectedErrorType := StopJobDataPlaneFailed

	response := StopJobResponseError(expectedErr, expectedErrorType)

	if response.IsSuccess {
		t.Errorf("expected IsSuccess to be false, got %t", response.IsSuccess)
	}

	if !response.IsError {
		t.Errorf("expected IsError to be true, got %t", response.IsError)
	}

	if response.Message != expectedErr.Error() {
		t.Errorf("expected Message %q, got %q", expectedErr.Error(), response.Message)
	}

	if response.ErrorType != expectedErrorType {
		t.Errorf("expected ErrorType %q, got %q", expectedErrorType, response.ErrorType)
	}
}
