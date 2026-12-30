package get_job_logs

import (
	"errors"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/job_logs"
	data_plane "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/data_plane/mock"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

func TestGetJobLogsUseCaseExecute(t *testing.T) {
	tests := []struct {
		name              string
		request           GetJobLogsRequest
		mockLogs          job_logs.JobLogs
		mockError         error
		expectedError     bool
		expectedErrorType GetJobLogsErrorType
		expectedStdout    string
		expectedStderr    string
		expectCall        bool
	}{
		{
			name:    "successful execution",
			request: GetJobLogsRequest{JobId: "job-123"},
			mockLogs: job_logs.JobLogs{
				Stdout: "Job started",
				Stderr: "",
			},
			expectCall:     true,
			expectedStdout: "Job started",
		},
		{
			name:              "invalid request",
			request:           GetJobLogsRequest{JobId: ""},
			expectCall:        false,
			expectedError:     true,
			expectedErrorType: GetJobLogsValidationFailed,
		},
		{
			name:              "data plane error",
			request:           GetJobLogsRequest{JobId: "job-456"},
			mockError:         errors.New("failed to retrieve logs"),
			expectCall:        true,
			expectedError:     true,
			expectedErrorType: GetJobLogsDataPlaneFailed,
		},
		{
			name:    "job not found",
			request: GetJobLogsRequest{JobId: "job-404"},
			mockError: &application.DataPlaneError{
				StatusCode: 404,
				Body:       "job not found",
			},
			expectCall:        true,
			expectedError:     true,
			expectedErrorType: GetJobLogsJobNotFound,
		},
		{
			name:    "data plane server error",
			request: GetJobLogsRequest{JobId: "job-500"},
			mockError: &application.DataPlaneError{
				StatusCode: 500,
				Body:       "internal server error",
			},
			expectCall:        true,
			expectedError:     true,
			expectedErrorType: GetJobLogsDataPlaneFailed,
		},
		{
			name:       "empty logs",
			request:    GetJobLogsRequest{JobId: "job-789"},
			mockLogs:   job_logs.JobLogs{},
			expectCall: true,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			mock := &data_plane.MockDataPlane{}
			mock.GetJobLogsMethod.ReturnValue = tt.mockLogs
			mock.GetJobLogsMethod.Err = tt.mockError

			useCase := GetJobLogsUseCase{
				DataPlane: mock,
			}

			response := useCase.Execute(tt.request)

			if response.IsError != tt.expectedError {
				t.Errorf("expected IsError %v, got %v", tt.expectedError, response.IsError)
			}

			if response.ErrorType != tt.expectedErrorType {
				t.Errorf(
					"expected ErrorType %q, got %q",
					tt.expectedErrorType,
					response.ErrorType,
				)
			}

			if response.Stdout != tt.expectedStdout {
				t.Errorf("expected stdout %q, got %q", tt.expectedStdout, response.Stdout)
			}

			if response.Stderr != tt.expectedStderr {
				t.Errorf("expected stderr %q, got %q", tt.expectedStderr, response.Stderr)
			}

			expectedCalls := boolToInt(tt.expectCall)
			if mock.GetJobLogsMethod.CallCount != expectedCalls {
				t.Errorf(
					"expected %d DataPlane calls, got %d",
					expectedCalls,
					mock.GetJobLogsMethod.CallCount,
				)
			}

			if tt.expectCall {
				if len(mock.GetJobLogsMethod.Inputs) != 1 ||
					mock.GetJobLogsMethod.Inputs[0] != tt.request.JobId {
					t.Errorf("expected DataPlane to receive job ID %q", tt.request.JobId)
				}
			}
		})
	}
}

func boolToInt(value bool) int {
	if value {
		return 1
	}
	return 0
}

func TestNewGetJobLogsUseCase_WiresDependencies(t *testing.T) {
	dataPlane := &data_plane.MockDataPlane{}

	useCase := NewGetJobLogsUseCase(dataPlane)

	if useCase.DataPlane != dataPlane {
		t.Errorf("expected data plane to be wired")
	}
}
