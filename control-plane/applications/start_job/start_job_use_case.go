package start_job

import (
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/app"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/repository"
)

type StartJobUseCase struct {
	codeRepo    repository.ICodeRepository
	serviceRepo repository.IServiceRepository
	dataPlane   application.IDataPlane
}

func NewStartJobUseCase(
	codeRepo repository.ICodeRepository,
	serviceRepo repository.IServiceRepository,
	dataPlane application.IDataPlane,
) *StartJobUseCase {
	return &StartJobUseCase{
		codeRepo:    codeRepo,
		serviceRepo: serviceRepo,
		dataPlane:   dataPlane,
	}
}

func (s *StartJobUseCase) Execute(request StartJobRequest) (StartJobResponse, error) {
	// Validate request
	err := request.IsValid()
	if err != nil {
		return StartJobResponseError(err, StartJobValidationFailed), nil
	}

	// Validate and create resource
	newResource, err := resource.NewResource(
		float32(request.CpuResource),
		float32(request.MemoryResource),
	)
	if err != nil {
		return StartJobResponseError(err, StartJobResourceCreationFailed), nil
	}

	// Save code and retrieve code path
	codepath, err := s.codeRepo.Save(request.CodeFile)
	if err != nil {
		return StartJobResponseError(err, StartJobCodeSaveFailed), nil
	}

	// Create application and service
	newApp := app.CreateApp(codepath, request.StartCommand)
	newService := service.CreateService(*newApp, *newResource, request.Name)

	// Save service
	err = s.serviceRepo.Create(newService)
	if err != nil {
		return StartJobResponseError(err, StartJobServiceCreationFailed), nil
	}

	// Start job on data plane
	err = s.dataPlane.StartJob(newService)
	if err != nil {
		return StartJobResponseError(err, StartJobDataPlaneFailed), nil
	}

	return StartJobResponseSuccess(), nil
}
