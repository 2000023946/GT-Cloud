package get_job_resources

import (
	"errors"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
	data_plane "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/data_plane/mock"
	service_repository "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/service_repository/mock"
)

func TestGetJobResourcesUseCase_Create(t *testing.T) {
	t.Run("job does not exist", func(t *testing.T) {
		repo := &service_repository.MockServiceRepository{}
		repo.GetMethod.Err = errors.New("job not found")

		dataPlane := &data_plane.MockDataPlane{}

		useCase := GetJobResourcesUseCase{
			service_repository: repo,
			data_plane:         dataPlane,
		}

		response := useCase.Create(GetJobResourcesRequest{
			JobId: "job-123",
		})

		if !response.IsError {
			t.Fatal("expected error response")
		}

		if response.Message != "job not found" {
			t.Errorf("expected message %q, got %q", "job not found", response.Message)
		}

		if response.ErrorType != GetJobResourcesServiceRetrievalFailed {
			t.Errorf(
				"expected error type %q, got %q",
				GetJobResourcesServiceRetrievalFailed,
				response.ErrorType,
			)
		}

		if dataPlane.GetJobResourcesMethod.CallCount != 0 {
			t.Error("data plane should not be called when job does not exist")
		}

		if repo.GetMethod.CallCount != 1 {
			t.Errorf("expected 1 repository Get call, got %d",
				repo.GetMethod.CallCount)
		}
	})

	t.Run("data plane returns error", func(t *testing.T) {
		repo := &service_repository.MockServiceRepository{}
		repo.GetMethod.ReturnValue = service.Service{ID: "job-123"}

		dataPlane := &data_plane.MockDataPlane{}
		dataPlane.GetJobResourcesMethod.Err = errors.New("failed to retrieve resources")

		useCase := GetJobResourcesUseCase{
			service_repository: repo,
			data_plane:         dataPlane,
		}

		response := useCase.Create(GetJobResourcesRequest{
			JobId: "job-123",
		})

		if !response.IsError {
			t.Fatal("expected error response")
		}

		if response.Message != "failed to retrieve resources" {
			t.Errorf(
				"expected message %q, got %q",
				"failed to retrieve resources",
				response.Message,
			)
		}

		if response.ErrorType != GetJobResourcesDataPlaneFailed {
			t.Errorf(
				"expected error type %q, got %q",
				GetJobResourcesDataPlaneFailed,
				response.ErrorType,
			)
		}

		if dataPlane.GetJobResourcesMethod.CallCount != 1 {
			t.Errorf("expected 1 data plane call, got %d",
				dataPlane.GetJobResourcesMethod.CallCount)
		}

		if repo.GetMethod.CallCount != 1 {
			t.Errorf("expected 1 repository Get call, got %d",
				repo.GetMethod.CallCount)
		}
	})

	t.Run("successful resource retrieval", func(t *testing.T) {
		repo := &service_repository.MockServiceRepository{}
		repo.GetMethod.ReturnValue = service.Service{
			ID: "job-123",
			Resources: resource.Resource{
				CPU:    4,
				Memory: 1024,
			},
		}

		dataPlane := &data_plane.MockDataPlane{}
		dataPlane.GetJobResourcesMethod.ReturnValue = resource.Resource{
			CPU:    2.5,
			Memory: 512,
		}

		useCase := GetJobResourcesUseCase{
			service_repository: repo,
			data_plane:         dataPlane,
		}

		response := useCase.Create(GetJobResourcesRequest{
			JobId: "job-123",
		})

		if response.IsError {
			t.Fatalf("expected success response, got error: %s", response.Message)
		}

		if response.Message != "" {
			t.Errorf("expected empty message, got %q", response.Message)
		}

		if response.ErrorType != "" {
			t.Errorf("expected empty ErrorType, got %q", response.ErrorType)
		}

		if response.CpuUsed != 2.5 {
			t.Errorf("expected CpuUsed 2.5, got %v", response.CpuUsed)
		}

		if response.MemoryUsed != 512 {
			t.Errorf("expected MemoryUsed 512, got %v", response.MemoryUsed)
		}

		if response.CpuMax != 4 {
			t.Errorf("expected CpuMax 4, got %v", response.CpuMax)
		}

		if response.MemoryMax != 1024 {
			t.Errorf("expected MemoryMax 1024, got %v", response.MemoryMax)
		}

		if dataPlane.GetJobResourcesMethod.CallCount != 1 {
			t.Errorf("expected 1 data plane call, got %d",
				dataPlane.GetJobResourcesMethod.CallCount)
		}

		if repo.GetMethod.CallCount != 1 {
			t.Errorf("expected 1 repository Get call, got %d",
				repo.GetMethod.CallCount)
		}

		if len(dataPlane.GetJobResourcesMethod.Inputs) != 1 ||
			dataPlane.GetJobResourcesMethod.Inputs[0] != "job-123" {
			t.Error("expected data plane to receive job ID job-123")
		}

		if len(repo.GetMethod.Inputs) != 1 ||
			repo.GetMethod.Inputs[0] != "job-123" {
			t.Error("expected repository to receive job ID job-123")
		}
	})
}

func TestNewGetJobResourcesUseCase_WiresDependencies(t *testing.T) {
	repo := &service_repository.MockServiceRepository{}
	dataPlane := &data_plane.MockDataPlane{}

	useCase := NewGetJobResourcesUseCase(repo, dataPlane)

	if useCase.service_repository != repo {
		t.Errorf("expected service repository to be wired")
	}

	if useCase.data_plane != dataPlane {
		t.Errorf("expected data plane to be wired")
	}
}
