package stop_job

import (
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
	// Send delete signal to data plane
	err := s.dataPlane.DeleteJob(request.JobID)
	if err != nil {
		return StopJobResponseError(err, StopJobDataPlaneFailed)
	}

	// Retrieve the service
	job, err := s.serviceRepo.Get(request.JobID)
	if err != nil {
		return StopJobResponseError(err, StopJobServiceRetrievalFailed)
	}

	// Delete the code
	err = s.codeRepo.Delete(job.App.CodePath)
	if err != nil {
		return StopJobResponseError(err, StopJobCodeDeletionFailed)
	}

	// Delete the service
	err = s.serviceRepo.Delete(request.JobID)
	if err != nil {
		return StopJobResponseError(err, StopJobServiceDeletionFailed)
	}

	return StopJobResponseSuccess()
}
