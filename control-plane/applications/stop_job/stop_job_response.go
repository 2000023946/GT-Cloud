
package stop_job

type StopJobErrorType string

const (
	StopJobNotFound               StopJobErrorType = "NOT_FOUND"
	StopJobDataPlaneFailed        StopJobErrorType = "DATA_PLANE_FAILED"
	StopJobServiceRetrievalFailed StopJobErrorType = "SERVICE_RETRIEVAL_FAILED"
	StopJobCodeDeletionFailed    StopJobErrorType = "CODE_DELETION_FAILED"
	StopJobServiceDeletionFailed StopJobErrorType = "SERVICE_DELETION_FAILED"
)

type StopJobResponse struct {
	IsSuccess bool
	IsError   bool
	Message   string
	ErrorType StopJobErrorType
}

func StopJobResponseSuccess() StopJobResponse {
	return StopJobResponse{
		IsSuccess: true,
		IsError:   false,
		Message:   "",
	}
}

func StopJobResponseError(err error, errorType StopJobErrorType) StopJobResponse {
	return StopJobResponse{
		IsSuccess: false,
		IsError:   true,
		Message:   err.Error(),
		ErrorType: errorType,
	}
}
