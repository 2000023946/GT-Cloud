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
	return &GetJobsUseCase{serviceRepo: serviceRepo, dataPlane: dataPlane}
}

func (s *GetJobsUseCase) Execute() GetJobsResponse {
	// calls the service repo and then returns if there is error returns proper response object
	data_plane_jobs, err := s.dataPlane.GetAllJobs()
	if err != nil {
		return GetJobsResponseError(err.Error())
	}

	// update the service Repo with the data plane and return the updated list
	updated_services, err := s.serviceRepo.UpdateWithDataPlane(data_plane_jobs)
	if err != nil {
		return GetJobsResponseError(err.Error())
	}
	return GetJobsResponseSuccess(updated_services)
}
