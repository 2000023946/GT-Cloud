package start_job

type StartJobErrorType string

const (
	StartJobValidationFailed       StartJobErrorType = "VALIDATION_FAILED"
	StartJobResourceCreationFailed StartJobErrorType = "RESOURCE_CREATION_FAILED"
	StartJobCodeSaveFailed         StartJobErrorType = "CODE_SAVE_FAILED"
	StartJobServiceCreationFailed  StartJobErrorType = "SERVICE_CREATION_FAILED"
	StartJobDataPlaneFailed        StartJobErrorType = "DATA_PLANE_FAILED"
	StartJobDataPlaneRejected      StartJobErrorType = "DATA_PLANE_REJECTED"
)

type StartJobResponse struct {
	IsError   bool
	Message   string
	ErrorType StartJobErrorType
}

func StartJobResponseError(err error, errorType StartJobErrorType) StartJobResponse {
	return StartJobResponse{
		IsError:   true,
		Message:   err.Error(),
		ErrorType: errorType,
	}
}

func StartJobResponseSuccess() StartJobResponse {
	return StartJobResponse{
		IsError: false,
		Message: "Job has successfully been started",
	}
}
