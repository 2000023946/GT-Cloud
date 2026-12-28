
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
	tests := []struct {
		name          string
		err           error
		errorType     StopJobErrorType
		expectedError string
	}{
		{
			name:          "job not found",
			err:           errors.New("job not found"),
			errorType:     StopJobNotFound,
			expectedError: "job not found",
		},
		{
			name:          "data plane system failure",
			err:           errors.New("data plane system failure"),
			errorType:     StopJobDataPlaneFailed,
			expectedError: "data plane system failure",
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			response := StopJobResponseError(tt.err, tt.errorType)

			if response.IsSuccess {
				t.Error("expected IsSuccess to be false")
			}

			if !response.IsError {
				t.Error("expected IsError to be true")
			}

			if response.Message != tt.expectedError {
				t.Errorf("expected Message %q, got %q", tt.expectedError, response.Message)
			}

			if response.ErrorType != tt.errorType {
				t.Errorf("expected ErrorType %q, got %q", tt.errorType, response.ErrorType)
			}
		})
	}
}
