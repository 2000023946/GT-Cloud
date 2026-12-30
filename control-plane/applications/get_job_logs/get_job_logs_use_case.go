package get_job_logs

import (
	"errors"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

type GetJobLogsUseCase struct {
	DataPlane application.IDataPlane
}

func NewGetJobLogsUseCase(dataPlane application.IDataPlane) *GetJobLogsUseCase {
	return &GetJobLogsUseCase{DataPlane: dataPlane}
}

func (s *GetJobLogsUseCase) Execute(request GetJobLogsRequest) GetJobLogsResponse {
	if !request.Validate() {
		return GetJobLogsResponseError(
			"Job Id cannot be empty!",
			GetJobLogsValidationFailed,
		)
	}

	jobLogs, err := s.DataPlane.GetJobLogs(request.JobId)
	if err != nil {
		var dataPlaneErr *application.DataPlaneError

		if errors.As(err, &dataPlaneErr) && dataPlaneErr != nil && dataPlaneErr.StatusCode == 404 {
			return GetJobLogsResponseError(
				"Job not found!",
				GetJobLogsJobNotFound,
			)
		}

		return GetJobLogsResponseError(
			"Job Logs could not be fetched!",
			GetJobLogsDataPlaneFailed,
		)
	}

	return GetJobLogsResponseSuccess(jobLogs.Stdout, jobLogs.Stderr)
}
