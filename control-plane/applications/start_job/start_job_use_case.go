package start_job

import (
	"errors"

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
	err := request.IsValid()
	if err != nil {
		return StartJobResponseError(err, StartJobValidationFailed), nil
	}

	newResource, err := resource.NewResource(
		float32(request.CpuResource),
		float32(request.MemoryResource),
	)
	if err != nil {
		return StartJobResponseError(err, StartJobResourceCreationFailed), nil
	}

	codepath, err := s.codeRepo.Save(request.CodeFile)
	if err != nil {
		return StartJobResponseError(err, StartJobCodeSaveFailed), nil
	}

	newApp := app.CreateApp(codepath, request.StartCommand)
	newService := service.CreateService(*newApp, *newResource, request.Name)

	err = s.serviceRepo.Create(newService)
	if err != nil {
		s.deleteCode(codepath)
		return StartJobResponseError(err, StartJobServiceCreationFailed), nil
	}

	err = s.dataPlane.StartJob(newService)
	if err != nil {
		s.deleteService(newService.ID)
		s.deleteCode(codepath)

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

// deleteService is a best effort rollback step.
func (s *StartJobUseCase) deleteService(serviceID string) {
	if err := s.serviceRepo.Delete(serviceID); err != nil {
		return
	}
}

// deleteCode is a best effort rollback step.
func (s *StartJobUseCase) deleteCode(codepath string) {
	if err := s.codeRepo.Delete(codepath); err != nil {
		return
	}
}
