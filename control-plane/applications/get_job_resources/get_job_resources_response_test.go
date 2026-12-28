package get_job_resources

import "testing"

func TestGetJobResourcesResponseSuccess(t *testing.T) {
	t.Run("success response contains correct values", func(t *testing.T) {
		cpuUsed := float32(25.5)
		memoryUsed := float32(512.75)
		cpuMax := float32(100)
		memoryMax := float32(1024)

		response := GetJobResourcesResponseSuccess(
			cpuUsed,
			memoryUsed,
			cpuMax,
			memoryMax,
		)

		if response.CpuUsed != cpuUsed {
			t.Errorf("expected CpuUsed %v, got %v", cpuUsed, response.CpuUsed)
		}

		if response.MemoryUsed != memoryUsed {
			t.Errorf("expected MemoryUsed %v, got %v", memoryUsed, response.MemoryUsed)
		}

		if response.CpuMax != cpuMax {
			t.Errorf("expected CpuMax %v, got %v", cpuMax, response.CpuMax)
		}

		if response.MemoryMax != memoryMax {
			t.Errorf("expected MemoryMax %v, got %v", memoryMax, response.MemoryMax)
		}

		if response.IsError {
			t.Error("expected IsError to be false")
		}

		if response.Message != "" {
			t.Errorf("expected empty Message, got %q", response.Message)
		}

		if response.ErrorType != "" {
			t.Errorf("expected empty ErrorType, got %q", response.ErrorType)
		}
	})
}

func TestGetJobResourcesResponseError(t *testing.T) {
	t.Run("service retrieval error response", func(t *testing.T) {
		testGetJobResourcesErrorResponse(
			t,
			"job not found",
			GetJobResourcesServiceRetrievalFailed,
		)
	})

	t.Run("data plane error response", func(t *testing.T) {
		testGetJobResourcesErrorResponse(
			t,
			"failed to retrieve resources",
			GetJobResourcesDataPlaneFailed,
		)
	})
}

func testGetJobResourcesErrorResponse(
	t *testing.T,
	message string,
	errorType GetJobResourcesErrorType,
) {
	t.Helper()

	response := GetJobResourcesResponseError(message, errorType)

	if !response.IsError {
		t.Error("expected IsError to be true")
	}

	if response.Message != message {
		t.Errorf("expected Message %q, got %q", message, response.Message)
	}

	if response.ErrorType != errorType {
		t.Errorf("expected ErrorType %q, got %q", errorType, response.ErrorType)
	}

	if response.CpuUsed != 0 ||
		response.MemoryUsed != 0 ||
		response.CpuMax != 0 ||
		response.MemoryMax != 0 {
		t.Error("expected resource values to be zero in error response")
	}
}
