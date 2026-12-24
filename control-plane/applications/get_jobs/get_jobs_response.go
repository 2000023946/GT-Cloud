package get_jobs

import "github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"

type GetJobsErrorType string

const (
	GetJobsDataPlaneFailed              GetJobsErrorType = "DATA_PLANE_FAILED"
	GetJobsServiceSynchronizationFailed GetJobsErrorType = "SERVICE_SYNCHRONIZATION_FAILED"
)

type GetJobsResponse struct {
	Jobs      []JobDto
	IsError   bool
	Message   string
	ErrorType GetJobsErrorType
}

func GetJobsResponseSuccess(services []service.Service) GetJobsResponse {
	jobDtos := CreateJobDtos(services)
	return GetJobsResponse{Jobs: jobDtos}
}

func GetJobsResponseError(message string, errorType GetJobsErrorType) GetJobsResponse {
	return GetJobsResponse{
		IsError:   true,
		Message:   message,
		ErrorType: errorType,
	}
}
