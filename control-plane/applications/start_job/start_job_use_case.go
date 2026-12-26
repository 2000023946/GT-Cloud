package start_job

import (
	"errors"
	"log"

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
		s.deleteCode(codepath)
		return StartJobResponseError(err, StartJobServiceCreationFailed), nil
	}

	// Start job on data plane
	err = s.dataPlane.StartJob(newService)
	if err != nil {
		s.deleteService(newService.ID)
		s.deleteCode(codepath)

		// A 4xx means the data plane rejected the job, not a system failure
		var dataPlaneErr *application.DataPlaneError
		if errors.As(err, &dataPlaneErr) &&
			dataPlaneErr.StatusCode >= 400 &&
			dataPlaneErr.StatusCode < 500 {
			return StartJobResponseError(err, StartJobDataPlaneRejected), nil
		}

		return StartJobResponseError(err, StartJobDataPlaneFailed), nil
	}

	return StartJobResponseSuccess(), nil
}

// deleteService is a best effort rollback step, a failure is only logged
func (s *StartJobUseCase) deleteService(serviceID string) {
	if err := s.serviceRepo.Delete(serviceID); err != nil {
		log.Printf("[StartJob] rollback failed to delete service %s: %v", serviceID, err)
	}
}

// deleteCode is a best effort rollback step, a failure is only logged
func (s *StartJobUseCase) deleteCode(codepath string) {
	if err := s.codeRepo.Delete(codepath); err != nil {
		log.Printf("[StartJob] rollback failed to delete code %s: %v", codepath, err)
	}
}
