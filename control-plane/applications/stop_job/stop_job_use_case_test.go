package stop_job

import (
	"errors"
	"testing"

	code_repository "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/code_repository/mock"
	data_plane "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/data_plane/mock"
	service_repository "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/service_repository/mock"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

func TestStopJobUseCaseSuccess(t *testing.T) {
	repo := &service_repository.MockServiceRepository{}
	dataPlane := &data_plane.MockDataPlane{}
	codeRepo := &code_repository.MockCodeRepository{}

	useCase := StopJobUseCase{
		serviceRepo: repo,
		dataPlane:   dataPlane,
		codeRepo:    codeRepo,
	}

	response := useCase.Execute(StopJobRequest{JobID: "job-123"})

	if !response.IsSuccess {
		t.Errorf("expected IsSuccess to be true")
	}

	if response.IsError {
		t.Errorf("expected IsError to be false")
	}

	if response.ErrorType != "" {
		t.Errorf("expected empty error type, got %q", response.ErrorType)
	}

	if dataPlane.DeleteJobMethod.CallCount != 1 {
		t.Errorf("expected 1 data plane DeleteJob call, got %d", dataPlane.DeleteJobMethod.CallCount)
	}

	if repo.GetMethod.CallCount != 1 {
		t.Errorf("expected 1 repository Get call, got %d", repo.GetMethod.CallCount)
	}

	if codeRepo.DeleteMethod.CallCount != 1 {
		t.Errorf("expected 1 code repository Delete call, got %d", codeRepo.DeleteMethod.CallCount)
	}

	if repo.DeleteMethod.CallCount != 1 {
		t.Errorf("expected 1 service repository Delete call, got %d", repo.DeleteMethod.CallCount)
	}

	if len(dataPlane.DeleteJobMethod.Inputs) != 1 ||
		dataPlane.DeleteJobMethod.Inputs[0] != "job-123" {
		t.Errorf("expected data plane job ID job-123")
	}

	if len(repo.DeleteMethod.Inputs) != 1 ||
		repo.DeleteMethod.Inputs[0] != "job-123" {
		t.Errorf("expected repository job ID job-123")
	}
}

func TestStopJobUseCaseDataPlaneNotFound(t *testing.T) {
	repo := &service_repository.MockServiceRepository{}
	dataPlane := &data_plane.MockDataPlane{}
	dataPlane.DeleteJobMethod.Err = &application.DataPlaneError{
		StatusCode: 404,
		Body:       "job not found",
	}

	codeRepo := &code_repository.MockCodeRepository{}

	useCase := StopJobUseCase{
		serviceRepo: repo,
		dataPlane:   dataPlane,
		codeRepo:    codeRepo,
	}

	response := useCase.Execute(StopJobRequest{JobID: "job-123"})

	if response.IsSuccess || !response.IsError {
		t.Errorf("expected an error response")
	}

	if response.ErrorType != StopJobNotFound {
		t.Errorf("expected error type %q, got %q", StopJobNotFound, response.ErrorType)
	}

	if response.Message != "data plane request failed: HTTP 404: job not found" {
		t.Errorf("expected message %q, got %q",
			"data plane request failed: HTTP 404: job not found",
			response.Message)
	}

	if dataPlane.DeleteJobMethod.CallCount != 1 {
		t.Errorf("expected 1 data plane DeleteJob call, got %d", dataPlane.DeleteJobMethod.CallCount)
	}

	if repo.GetMethod.CallCount != 0 {
		t.Errorf("expected repository Get not to be called, got %d calls", repo.GetMethod.CallCount)
	}

	if codeRepo.DeleteMethod.CallCount != 0 {
		t.Errorf("expected code repository Delete not to be called, got %d calls", codeRepo.DeleteMethod.CallCount)
	}

	if repo.DeleteMethod.CallCount != 0 {
		t.Errorf("expected service repository Delete not to be called, got %d calls", repo.DeleteMethod.CallCount)
	}
}

func TestStopJobUseCaseDataPlaneSystemError(t *testing.T) {
	repo := &service_repository.MockServiceRepository{}
	dataPlane := &data_plane.MockDataPlane{}
	dataPlane.DeleteJobMethod.Err = &application.DataPlaneError{
		StatusCode: 500,
		Body:       "internal server error",
	}

	codeRepo := &code_repository.MockCodeRepository{}

	useCase := StopJobUseCase{
		serviceRepo: repo,
		dataPlane:   dataPlane,
		codeRepo:    codeRepo,
	}

	response := useCase.Execute(StopJobRequest{JobID: "job-123"})

	if response.IsSuccess || !response.IsError {
		t.Errorf("expected an error response")
	}

	if response.ErrorType != StopJobDataPlaneFailed {
		t.Errorf("expected error type %q, got %q", StopJobDataPlaneFailed, response.ErrorType)
	}

	if response.Message != "data plane request failed: HTTP 500: internal server error" {
		t.Errorf("expected message %q, got %q",
			"data plane request failed: HTTP 500: internal server error",
			response.Message)
	}

	if dataPlane.DeleteJobMethod.CallCount != 1 {
		t.Errorf("expected 1 data plane DeleteJob call, got %d", dataPlane.DeleteJobMethod.CallCount)
	}

	if repo.GetMethod.CallCount != 0 {
		t.Errorf("expected repository Get not to be called, got %d calls", repo.GetMethod.CallCount)
	}

	if codeRepo.DeleteMethod.CallCount != 0 {
		t.Errorf("expected code repository Delete not to be called, got %d calls", codeRepo.DeleteMethod.CallCount)
	}

	if repo.DeleteMethod.CallCount != 0 {
		t.Errorf("expected service repository Delete not to be called, got %d calls", repo.DeleteMethod.CallCount)
	}
}

func TestStopJobUseCaseGetRepositoryError(t *testing.T) {
	repo := &service_repository.MockServiceRepository{}
	repo.GetMethod.Err = errors.New("service retrieval failed")

	dataPlane := &data_plane.MockDataPlane{}
	codeRepo := &code_repository.MockCodeRepository{}

	useCase := StopJobUseCase{
		serviceRepo: repo,
		dataPlane:   dataPlane,
		codeRepo:    codeRepo,
	}

	response := useCase.Execute(StopJobRequest{JobID: "job-123"})

	if response.IsSuccess || !response.IsError {
		t.Errorf("expected an error response")
	}

	if response.ErrorType != StopJobServiceRetrievalFailed {
		t.Errorf("expected error type %q, got %q", StopJobServiceRetrievalFailed, response.ErrorType)
	}

	if response.Message != "service retrieval failed" {
		t.Errorf("expected message %q, got %q", "service retrieval failed", response.Message)
	}

	if dataPlane.DeleteJobMethod.CallCount != 1 {
		t.Errorf("expected 1 data plane DeleteJob call, got %d", dataPlane.DeleteJobMethod.CallCount)
	}

	if codeRepo.DeleteMethod.CallCount != 0 {
		t.Errorf("expected code repository Delete not to be called, got %d calls", codeRepo.DeleteMethod.CallCount)
	}

	if repo.DeleteMethod.CallCount != 0 {
		t.Errorf("expected service repository Delete not to be called, got %d calls", repo.DeleteMethod.CallCount)
	}
}

func TestStopJobUseCaseCodeRepositoryError(t *testing.T) {
	repo := &service_repository.MockServiceRepository{}
	dataPlane := &data_plane.MockDataPlane{}

	codeRepo := &code_repository.MockCodeRepository{}
	codeRepo.DeleteMethod.Err = errors.New("code deletion failed")

	useCase := StopJobUseCase{
		serviceRepo: repo,
		dataPlane:   dataPlane,
		codeRepo:    codeRepo,
	}

	response := useCase.Execute(StopJobRequest{JobID: "job-123"})

	if response.IsSuccess || !response.IsError {
		t.Errorf("expected an error response")
	}

	if response.ErrorType != StopJobCodeDeletionFailed {
		t.Errorf("expected error type %q, got %q", StopJobCodeDeletionFailed, response.ErrorType)
	}

	if response.Message != "code deletion failed" {
		t.Errorf("expected message %q, got %q", "code deletion failed", response.Message)
	}

	if dataPlane.DeleteJobMethod.CallCount != 1 {
		t.Errorf("expected 1 data plane DeleteJob call, got %d", dataPlane.DeleteJobMethod.CallCount)
	}

	if repo.GetMethod.CallCount != 1 {
		t.Errorf("expected 1 repository Get call, got %d", repo.GetMethod.CallCount)
	}

	if codeRepo.DeleteMethod.CallCount != 1 {
		t.Errorf("expected 1 code repository Delete call, got %d", codeRepo.DeleteMethod.CallCount)
	}

	if repo.DeleteMethod.CallCount != 0 {
		t.Errorf("expected service repository Delete not to be called, got %d calls", repo.DeleteMethod.CallCount)
	}
}

func TestStopJobUseCaseServiceRepositoryDeleteError(t *testing.T) {
	repo := &service_repository.MockServiceRepository{}
	repo.DeleteMethod.Err = errors.New("service deletion failed")

	dataPlane := &data_plane.MockDataPlane{}
	codeRepo := &code_repository.MockCodeRepository{}

	useCase := StopJobUseCase{
		serviceRepo: repo,
		dataPlane:   dataPlane,
		codeRepo:    codeRepo,
	}

	response := useCase.Execute(StopJobRequest{JobID: "job-123"})

	if response.IsSuccess || !response.IsError {
		t.Errorf("expected an error response")
	}

	if response.ErrorType != StopJobServiceDeletionFailed {
		t.Errorf("expected error type %q, got %q", StopJobServiceDeletionFailed, response.ErrorType)
	}

	if response.Message != "service deletion failed" {
		t.Errorf("expected message %q, got %q", "service deletion failed", response.Message)
	}

	if dataPlane.DeleteJobMethod.CallCount != 1 {
		t.Errorf("expected 1 data plane DeleteJob call, got %d", dataPlane.DeleteJobMethod.CallCount)
	}

	if repo.GetMethod.CallCount != 1 {
		t.Errorf("expected 1 repository Get call, got %d", repo.GetMethod.CallCount)
	}

	if codeRepo.DeleteMethod.CallCount != 1 {
		t.Errorf("expected 1 code repository Delete call, got %d", codeRepo.DeleteMethod.CallCount)
	}

	if repo.DeleteMethod.CallCount != 1 {
		t.Errorf("expected 1 service repository Delete call, got %d", repo.DeleteMethod.CallCount)
	}
}

func TestNewStopJobUseCase_WiresDependencies(t *testing.T) {
	repo := &service_repository.MockServiceRepository{}
	dataPlane := &data_plane.MockDataPlane{}
	codeRepo := &code_repository.MockCodeRepository{}

	useCase := NewStopJobUseCase(repo, dataPlane, codeRepo)

	if useCase.serviceRepo != repo {
		t.Errorf("expected service repository to be wired")
	}
	if useCase.dataPlane != dataPlane {
		t.Errorf("expected data plane to be wired")
	}
	if useCase.codeRepo != codeRepo {
		t.Errorf("expected code repository to be wired")
	}
}
