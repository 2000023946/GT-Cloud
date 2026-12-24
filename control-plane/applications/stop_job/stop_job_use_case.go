package stop_job

import (
	"errors"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/repository"
)

type StopJobUseCase struct {
	serviceRepo repository.IServiceRepository
	dataPlane   application.IDataPlane
	codeRepo    repository.ICodeRepository
}

func NewStopJobUseCase(
	serviceRepo repository.IServiceRepository,
	dataPlane application.IDataPlane,
	codeRepo repository.ICodeRepository,
) *StopJobUseCase {
	return &StopJobUseCase{
		serviceRepo: serviceRepo,
		dataPlane:   dataPlane,
		codeRepo:    codeRepo,
	}
}

func (s *StopJobUseCase) Execute(request StopJobRequest) StopJobResponse {
	err := s.dataPlane.DeleteJob(request.JobID)
	if err != nil {
		var dataPlaneErr *application.DataPlaneError

		if errors.As(err, &dataPlaneErr) &&
			dataPlaneErr.StatusCode == 404 {
			return StopJobResponseError(err, StopJobNotFound)
		}

		return StopJobResponseError(err, StopJobDataPlaneFailed)
	}

	job, err := s.serviceRepo.Get(request.JobID)
	if err != nil {
		return StopJobResponseError(err, StopJobServiceRetrievalFailed)
	}

	err = s.codeRepo.Delete(job.App.CodePath)
	if err != nil {
		return StopJobResponseError(err, StopJobCodeDeletionFailed)
	}

	err = s.serviceRepo.Delete(request.JobID)
	if err != nil {
		return StopJobResponseError(err, StopJobServiceDeletionFailed)
	}

	return StopJobResponseSuccess()
}
