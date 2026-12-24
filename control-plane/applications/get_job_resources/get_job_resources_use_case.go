package get_job_resources

import (
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/repository"
)

type GetJobResourcesUseCase struct {
	service_repository repository.IServiceRepository
	data_plane         application.IDataPlane
}

func NewGetJobResourcesUseCase(
	serviceRepo repository.IServiceRepository,
	dataPlane application.IDataPlane,
) *GetJobResourcesUseCase {
	return &GetJobResourcesUseCase{
		service_repository: serviceRepo,
		data_plane:         dataPlane,
	}
}

func (s *GetJobResourcesUseCase) Create(request GetJobResourcesRequest) GetJobResourcesResponse {
	service, err := s.service_repository.Get(request.JobId)
	if err != nil {
		return GetJobResourcesResponseError(
			err.Error(),
			GetJobResourcesServiceRetrievalFailed,
		)
	}

	resource, err := s.data_plane.GetJobResources(request.JobId)
	if err != nil {
		return GetJobResourcesResponseError(
			err.Error(),
			GetJobResourcesDataPlaneFailed,
		)
	}

	return GetJobResourcesResponseSuccess(
		resource.CPU,
		resource.Memory,
		service.Resources.CPU,
		service.Resources.Memory,
	)
}
