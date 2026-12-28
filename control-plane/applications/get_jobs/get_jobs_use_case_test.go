package get_jobs

import (
	"errors"
	"reflect"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
	data_plane "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/data_plane/mock"
	service_repository "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/service_repository/mock"
)

func TestGetJobsUseCase_DataPlaneError(t *testing.T) {
	dataPlaneErr := errors.New("data plane unavailable")

	repo := &service_repository.MockServiceRepository{}
	dataPlane := &data_plane.MockDataPlane{}
	dataPlane.GetAllJobsMethod.Err = dataPlaneErr

	useCase := GetJobsUseCase{
		serviceRepo: repo,
		dataPlane:   dataPlane,
	}

	got := useCase.Execute()
	want := GetJobsResponseError(
		dataPlaneErr.Error(),
		GetJobsDataPlaneFailed,
	)

	if !reflect.DeepEqual(got, want) {
		t.Errorf("execute() = %+v, want %+v", got, want)
	}

	if repo.UpdateMethod.CallCount != 0 {
		t.Error("repository should not be updated when Data Plane returns an error")
	}

	if dataPlane.GetAllJobsMethod.CallCount != 1 {
		t.Errorf("expected 1 GetAllJobs call, got %d",
			dataPlane.GetAllJobsMethod.CallCount)
	}
}

func TestGetJobsUseCase_RepositoryError(t *testing.T) {
	repoErr := errors.New("repository update failed")

	dataPlaneJobs := []service.Service{
		{ID: "job-1", Name: "test-job"},
	}

	repo := &service_repository.MockServiceRepository{}
	repo.UpdateMethod.Err = repoErr

	dataPlane := &data_plane.MockDataPlane{}
	dataPlane.GetAllJobsMethod.ReturnValue = dataPlaneJobs

	useCase := GetJobsUseCase{
		serviceRepo: repo,
		dataPlane:   dataPlane,
	}

	got := useCase.Execute()
	want := GetJobsResponseError(
		repoErr.Error(),
		GetJobsServiceSynchronizationFailed,
	)

	if !reflect.DeepEqual(got, want) {
		t.Errorf("execute() = %+v, want %+v", got, want)
	}

	if repo.UpdateMethod.CallCount != 1 {
		t.Errorf("expected 1 repository update call, got %d",
			repo.UpdateMethod.CallCount)
	}

	if dataPlane.GetAllJobsMethod.CallCount != 1 {
		t.Errorf("expected 1 GetAllJobs call, got %d",
			dataPlane.GetAllJobsMethod.CallCount)
	}

	if len(repo.UpdateMethod.Inputs) != 1 ||
		!reflect.DeepEqual(repo.UpdateMethod.Inputs[0], dataPlaneJobs) {
		t.Error("expected repository Update to receive the jobs returned by the data plane")
	}
}

func TestGetJobsUseCase_Success(t *testing.T) {
	dataPlaneJobs := []service.Service{
		{ID: "job-1", Name: "test-job"},
	}

	updatedServices := []service.Service{
		{ID: "job-1", Name: "updated-job"},
	}

	repo := &service_repository.MockServiceRepository{}
	repo.UpdateMethod.ReturnValue = updatedServices

	dataPlane := &data_plane.MockDataPlane{}
	dataPlane.GetAllJobsMethod.ReturnValue = dataPlaneJobs

	useCase := GetJobsUseCase{
		serviceRepo: repo,
		dataPlane:   dataPlane,
	}

	got := useCase.Execute()
	want := GetJobsResponseSuccess(updatedServices)

	if !reflect.DeepEqual(got, want) {
		t.Errorf("execute() = %+v, want %+v", got, want)
	}

	if repo.UpdateMethod.CallCount != 1 {
		t.Errorf("expected 1 repository update call, got %d",
			repo.UpdateMethod.CallCount)
	}

	if dataPlane.GetAllJobsMethod.CallCount != 1 {
		t.Errorf("expected 1 GetAllJobs call, got %d",
			dataPlane.GetAllJobsMethod.CallCount)
	}

	if len(repo.UpdateMethod.Inputs) != 1 ||
		!reflect.DeepEqual(repo.UpdateMethod.Inputs[0], dataPlaneJobs) {
		t.Error("expected repository Update to receive the jobs returned by the data plane")
	}
}

func TestNewGetJobsUseCase_WiresDependencies(t *testing.T) {
	repo := &service_repository.MockServiceRepository{}
	dataPlane := &data_plane.MockDataPlane{}

	useCase := NewGetJobsUseCase(repo, dataPlane)

	if useCase.serviceRepo != repo {
		t.Errorf("expected service repository to be wired")
	}

	if useCase.dataPlane != dataPlane {
		t.Errorf("expected data plane to be wired")
	}
}
