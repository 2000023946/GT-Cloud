package get_job_logs

import "testing"

func TestGetJobLogsResponseSuccess(t *testing.T) {
	stdout := "Job started successfully"
	stderr := ""

	response := GetJobLogsResponseSuccess(stdout, stderr)

	if response.IsError {
		t.Errorf("expected IsError to be false, got true")
	}

	if response.Message != "" {
		t.Errorf("expected empty Message, got %q", response.Message)
	}

	if response.Stdout != stdout {
		t.Errorf("expected stdout %q, got %q", stdout, response.Stdout)
	}

	if response.Stderr != stderr {
		t.Errorf("expected stderr %q, got %q", stderr, response.Stderr)
	}

	if response.ErrorType != "" {
		t.Errorf("expected empty ErrorType, got %q", response.ErrorType)
	}
}

func TestGetJobLogsResponseValidationError(t *testing.T) {
	message := "Job Id cannot be empty!"

	response := GetJobLogsResponseError(message, GetJobLogsValidationFailed)

	if !response.IsError {
		t.Errorf("expected IsError to be true, got false")
	}

	if response.Message != message {
		t.Errorf("expected Message %q, got %q", message, response.Message)
	}

	if response.Stdout != "" {
		t.Errorf("expected empty stdout, got %q", response.Stdout)
	}

	if response.Stderr != "" {
		t.Errorf("expected empty stderr, got %q", response.Stderr)
	}

	if response.ErrorType != GetJobLogsValidationFailed {
		t.Errorf("expected ErrorType %q, got %q",
			GetJobLogsValidationFailed, response.ErrorType)
	}
}

func TestGetJobLogsResponseDataPlaneError(t *testing.T) {
	message := "Job Logs could not be fetched!"

	response := GetJobLogsResponseError(message, GetJobLogsDataPlaneFailed)

	if !response.IsError {
		t.Errorf("expected IsError to be true, got false")
	}

	if response.Message != message {
		t.Errorf("expected Message %q, got %q", message, response.Message)
	}

	if response.Stdout != "" {
		t.Errorf("expected empty stdout, got %q", response.Stdout)
	}

	if response.Stderr != "" {
		t.Errorf("expected empty stderr, got %q", response.Stderr)
	}

	if response.ErrorType != GetJobLogsDataPlaneFailed {
		t.Errorf("expected ErrorType %q, got %q",
			GetJobLogsDataPlaneFailed, response.ErrorType)
	}
}

func TestGetJobLogsResponseJobNotFound(t *testing.T) {
	message := "Job not found!"

	response := GetJobLogsResponseError(message, GetJobLogsJobNotFound)

	if !response.IsError {
		t.Errorf("expected IsError to be true, got false")
	}

	if response.Message != message {
		t.Errorf("expected Message %q, got %q", message, response.Message)
	}

	if response.Stdout != "" {
		t.Errorf("expected empty stdout, got %q", response.Stdout)
	}

	if response.Stderr != "" {
		t.Errorf("expected empty stderr, got %q", response.Stderr)
	}

	if response.ErrorType != GetJobLogsJobNotFound {
		t.Errorf("expected ErrorType %q, got %q",
			GetJobLogsJobNotFound, response.ErrorType)
	}
}