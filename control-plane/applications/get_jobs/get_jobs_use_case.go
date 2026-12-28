package get_jobs

import (
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/repository"
)

type GetJobsUseCase struct {
	serviceRepo repository.IServiceRepository
	dataPlane   application.IDataPlane
}

func NewGetJobsUseCase(
	serviceRepo repository.IServiceRepository,
	dataPlane application.IDataPlane,
) *GetJobsUseCase {
	return &GetJobsUseCase{
		serviceRepo: serviceRepo,
		dataPlane:   dataPlane,
	}
}

func (s *GetJobsUseCase) Execute() GetJobsResponse {
	dataPlaneJobs, err := s.dataPlane.GetAllJobs()
	if err != nil {
		return GetJobsResponseError(err.Error(), GetJobsDataPlaneFailed)
	}

	updatedServices, err := s.serviceRepo.UpdateWithDataPlane(dataPlaneJobs)
	if err != nil {
		return GetJobsResponseError(err.Error(), GetJobsServiceSynchronizationFailed)
	}

	return GetJobsResponseSuccess(updatedServices)
}
