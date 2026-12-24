package start_job

import (
	"errors"
	"testing"

	code_repository "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/code_repository/mock"
	data_plane "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/data_plane/mock"
	file "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/file/mock"
	service_repository "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/service_repository/mock"
)

func TestStartJobUseCase_Execute(t *testing.T) {

	t.Run("invalid request", func(t *testing.T) {
		codeRepo := &code_repository.MockCodeRepository{}
		serviceRepo := &service_repository.MockServiceRepository{}
		dataPlane := &data_plane.MockDataPlane{}

		useCase := StartJobUseCase{
			codeRepo:    codeRepo,
			serviceRepo: serviceRepo,
			dataPlane:   dataPlane,
		}

		request := StartJobRequest{}

		response, err := useCase.Execute(request)

		if err != nil {
			t.Fatalf("expected nil error, got %v", err)
		}

		if !response.IsError {
			t.Error("expected error response")
		}

		if response.ErrorType != StartJobValidationFailed {
			t.Errorf("expected error type %q, got %q", StartJobValidationFailed, response.ErrorType)
		}

		if codeRepo.SaveMethod.Called ||
			serviceRepo.CreateMethod.Called ||
			dataPlane.StartJobMethod.Called {
			t.Error("dependencies should not be called for invalid request")
		}
	})

	t.Run("invalid resource", func(t *testing.T) {
		codeRepo := &code_repository.MockCodeRepository{}
		serviceRepo := &service_repository.MockServiceRepository{}
		dataPlane := &data_plane.MockDataPlane{}

		useCase := StartJobUseCase{
			codeRepo:    codeRepo,
			serviceRepo: serviceRepo,
			dataPlane:   dataPlane,
		}

		request := StartJobRequest{
			Name:           "test-job",
			StartCommand:   "go run main.go",
			CodeFile:       &file.MockCodeFile{},
			CpuResource:    0,
			MemoryResource: 512,
		}

		response, err := useCase.Execute(request)

		if err != nil {
			t.Fatalf("expected nil error, got %v", err)
		}

		if !response.IsError {
			t.Error("expected error response")
		}

		if response.ErrorType != StartJobValidationFailed {
			t.Errorf(
				"expected error type %q, got %q",
				StartJobValidationFailed,
				response.ErrorType,
			)
		}

		if codeRepo.SaveMethod.Called ||
			serviceRepo.CreateMethod.Called ||
			dataPlane.StartJobMethod.Called {
			t.Error("dependencies should not be called for invalid resource")
		}
	})

	t.Run("code repository error", func(t *testing.T) {
		expectedErr := errors.New("code save failed")

		codeRepo := &code_repository.MockCodeRepository{}
		codeRepo.SaveMethod.Err = expectedErr

		serviceRepo := &service_repository.MockServiceRepository{}
		dataPlane := &data_plane.MockDataPlane{}

		useCase := StartJobUseCase{
			codeRepo:    codeRepo,
			serviceRepo: serviceRepo,
			dataPlane:   dataPlane,
		}

		request := validStartJobRequest()

		response, err := useCase.Execute(request)

		if err != nil {
			t.Fatalf("expected nil error, got %v", err)
		}

		if !response.IsError {
			t.Error("expected error response")
		}

		if response.Message != expectedErr.Error() {
			t.Errorf("expected message %q, got %q", expectedErr.Error(), response.Message)
		}

		if response.ErrorType != StartJobCodeSaveFailed {
			t.Errorf("expected error type %q, got %q", StartJobCodeSaveFailed, response.ErrorType)
		}

		if !codeRepo.SaveMethod.Called {
			t.Error("expected code repository to be called")
		}

		if serviceRepo.CreateMethod.Called || dataPlane.StartJobMethod.Called {
			t.Error("service repository and data plane should not be called")
		}
	})

	t.Run("service repository error", func(t *testing.T) {
		expectedErr := errors.New("service creation failed")

		codeRepo := &code_repository.MockCodeRepository{}

		serviceRepo := &service_repository.MockServiceRepository{}
		serviceRepo.CreateMethod.Err = expectedErr

		dataPlane := &data_plane.MockDataPlane{}

		useCase := StartJobUseCase{
			codeRepo:    codeRepo,
			serviceRepo: serviceRepo,
			dataPlane:   dataPlane,
		}

		request := validStartJobRequest()

		response, err := useCase.Execute(request)

		if err != nil {
			t.Fatalf("expected nil error, got %v", err)
		}

		if !response.IsError {
			t.Error("expected error response")
		}

		if response.Message != expectedErr.Error() {
			t.Errorf("expected message %q, got %q", expectedErr.Error(), response.Message)
		}

		if response.ErrorType != StartJobServiceCreationFailed {
			t.Errorf("expected error type %q, got %q", StartJobServiceCreationFailed, response.ErrorType)
		}

		if !codeRepo.SaveMethod.Called || !serviceRepo.CreateMethod.Called {
			t.Error("expected code repository and service repository to be called")
		}

		if dataPlane.StartJobMethod.Called {
			t.Error("data plane should not be called")
		}
	})

	t.Run("data plane error", func(t *testing.T) {
		expectedErr := errors.New("data plane failed")

		codeRepo := &code_repository.MockCodeRepository{}
		serviceRepo := &service_repository.MockServiceRepository{}

		dataPlane := &data_plane.MockDataPlane{}
		dataPlane.StartJobMethod.Err = expectedErr

		useCase := StartJobUseCase{
			codeRepo:    codeRepo,
			serviceRepo: serviceRepo,
			dataPlane:   dataPlane,
		}

		request := validStartJobRequest()

		response, err := useCase.Execute(request)

		if err != nil {
			t.Fatalf("expected nil error, got %v", err)
		}

		if !response.IsError {
			t.Error("expected error response")
		}

		if response.Message != expectedErr.Error() {
			t.Errorf("expected message %q, got %q", expectedErr.Error(), response.Message)
		}

		if response.ErrorType != StartJobDataPlaneFailed {
			t.Errorf("expected error type %q, got %q", StartJobDataPlaneFailed, response.ErrorType)
		}

		if !codeRepo.SaveMethod.Called ||
			!serviceRepo.CreateMethod.Called ||
			!dataPlane.StartJobMethod.Called {
			t.Error("expected all dependencies to be called")
		}
	})

	t.Run("successful execution", func(t *testing.T) {
		codeRepo := &code_repository.MockCodeRepository{}
		codeRepo.SaveMethod.ReturnValue = "job-123/main.go"

		serviceRepo := &service_repository.MockServiceRepository{}
		dataPlane := &data_plane.MockDataPlane{}

		useCase := StartJobUseCase{
			codeRepo:    codeRepo,
			serviceRepo: serviceRepo,
			dataPlane:   dataPlane,
		}

		request := validStartJobRequest()

		response, err := useCase.Execute(request)

		if err != nil {
			t.Fatalf("expected nil error, got %v", err)
		}

		if response.IsError {
			t.Errorf("expected successful response, got %s", response.Message)
		}

		if response.Message != "Job has successfully been started" {
			t.Errorf("unexpected response message: %s", response.Message)
		}

		if response.ErrorType != "" {
			t.Errorf("expected empty error type for success, got %q", response.ErrorType)
		}

		if !codeRepo.SaveMethod.Called ||
			!serviceRepo.CreateMethod.Called ||
			!dataPlane.StartJobMethod.Called {
			t.Error("expected all dependencies to be called")
		}
	})
}

func validStartJobRequest() StartJobRequest {
	mockFile := file.CreateMockCodeFile("main.go", 100)

	return StartJobRequest{
		Name:           "test-job",
		StartCommand:   "go run main.go",
		CodeFile:       &mockFile,
		CpuResource:    1,
		MemoryResource: 1,
	}
}

func TestNewStartJobUseCase_WiresDependencies(t *testing.T) {
	codeRepo := &code_repository.MockCodeRepository{}
	repo := &service_repository.MockServiceRepository{}
	dataPlane := &data_plane.MockDataPlane{}

	useCase := NewStartJobUseCase(codeRepo, repo, dataPlane)

	if useCase.codeRepo != codeRepo {
		t.Errorf("expected code repository to be wired")
	}
	if useCase.serviceRepo != repo {
		t.Errorf("expected service repository to be wired")
	}
	if useCase.dataPlane != dataPlane {
		t.Errorf("expected data plane to be wired")
	}
}
