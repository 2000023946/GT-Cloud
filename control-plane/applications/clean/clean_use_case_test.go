package clean

import (
	"errors"
	"testing"

	data_plane "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/data_plane/mock"
	code_repository "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/code_repository/mock"
	service_repository "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/service_repository/mock"
)

func TestCleanUseCaseExecute(t *testing.T) {
	dataPlane := &data_plane.MockDataPlane{}
	codeStore := &code_repository.MockCodeRepository{}
	serviceStore := &service_repository.MockServiceRepository{}

	useCase := CleanUseCase{
		DataPlane:    dataPlane,
		CodeStore:    codeStore,
		ServiceStore: serviceStore,
	}

	err := useCase.Execute()

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !codeStore.DeleteAllCodeFilesMethod.Called {
		t.Error("expected DeleteAllCodeFiles to be called")
	}

	if !serviceStore.DeleteAllMethod.Called {
		t.Error("expected DeleteAll to be called")
	}

	if !dataPlane.DeleteAllJobsMethod.Called {
		t.Error("expected DeleteAllJobs to be called")
	}
}

func TestCleanUseCaseExecuteContinuesAfterErrors(t *testing.T) {
	dataPlane := &data_plane.MockDataPlane{}
	codeStore := &code_repository.MockCodeRepository{}
	serviceStore := &service_repository.MockServiceRepository{}

	codeStore.DeleteAllCodeFilesMethod.Err = errors.New("code cleanup failed")
	serviceStore.DeleteAllMethod.Err = errors.New("service cleanup failed")
	dataPlane.DeleteAllJobsMethod.Err = errors.New("data plane cleanup failed")

	useCase := CleanUseCase{
		DataPlane:    dataPlane,
		CodeStore:    codeStore,
		ServiceStore: serviceStore,
	}

	err := useCase.Execute()

	if err != nil {
		t.Fatalf("expected nil because Execute currently ignores errors, got %v", err)
	}

	if !codeStore.DeleteAllCodeFilesMethod.Called {
		t.Error("expected DeleteAllCodeFiles to be called")
	}

	if !serviceStore.DeleteAllMethod.Called {
		t.Error("expected DeleteAll to be called even after code cleanup error")
	}

	if !dataPlane.DeleteAllJobsMethod.Called {
		t.Error("expected DeleteAllJobs to be called even after previous errors")
	}
}