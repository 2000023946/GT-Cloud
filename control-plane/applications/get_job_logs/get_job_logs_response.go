package get_job_logs

type GetJobLogsErrorType string

const (
	GetJobLogsValidationFailed  GetJobLogsErrorType = "VALIDATION_FAILED"
	GetJobLogsDataPlaneFailed   GetJobLogsErrorType = "DATA_PLANE_FAILED"
	GetJobLogsJobNotFound       GetJobLogsErrorType = "JOB_NOT_FOUND"
)

type GetJobLogsResponse struct {
	IsError   bool
	Message   string
	Stdout    string
	Stderr    string
	ErrorType GetJobLogsErrorType
}

func GetJobLogsResponseSuccess(stdout string, stderr string) GetJobLogsResponse {
	return GetJobLogsResponse{
		Stdout:  stdout,
		Stderr:  stderr,
		Message: "",
		IsError: false,
	}
}

func GetJobLogsResponseError(
	message string,
	errorType GetJobLogsErrorType,
) GetJobLogsResponse {
	return GetJobLogsResponse{
		IsError:   true,
		Message:   message,
		Stdout:    "",
		Stderr:    "",
		ErrorType: errorType,
	}
}