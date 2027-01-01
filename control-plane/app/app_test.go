package app

import (
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_resources"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/start_job"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/stop_job"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/bootstrap"
	code_repository "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/code_repository/mock"
	data_plane "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/data_plane/mock"
	service_repository "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/service_repository/mock"
)

type testFixture struct {
	bootstrap   *bootstrap.MockBootstrap
	dataPlane   *data_plane.MockDataPlane
	serviceRepo *service_repository.MockServiceRepository
	codeRepo    *code_repository.MockCodeRepository
}

func newFixture() (IApp, *testFixture) {
	dp := &data_plane.MockDataPlane{}
	sr := &service_repository.MockServiceRepository{}
	cr := &code_repository.MockCodeRepository{}

	mb := &bootstrap.MockBootstrap{}
	mb.DataPlaneMock.ReturnValue = dp
	mb.ServiceRepositoryMock.ReturnValue = sr
	mb.CodeRepositoryMock.ReturnValue = cr

	fx := &testFixture{
		bootstrap:   mb,
		dataPlane:   dp,
		serviceRepo: sr,
		codeRepo:    cr,
	}
	return New(mb), fx
}

func TestNew_ReadsEachDependencyOnceAndBuildsAllUseCases(t *testing.T) {
	built, fx := newFixture()
	a, ok := built.(*app)
	if !ok {
		t.Fatalf("expected New to return *app, got %T", built)
	}

	if fx.bootstrap.DataPlaneMock.CallCount != 1 ||
		fx.bootstrap.ServiceRepositoryMock.CallCount != 1 ||
		fx.bootstrap.CodeRepositoryMock.CallCount != 1 {
		t.Errorf("expected each getter called once, got dp=%d sr=%d cr=%d",
			fx.bootstrap.DataPlaneMock.CallCount,
			fx.bootstrap.ServiceRepositoryMock.CallCount,
			fx.bootstrap.CodeRepositoryMock.CallCount)
	}
	if a.startJob == nil || a.stopJob == nil || a.getJobs == nil ||
		a.getJobLogs == nil || a.getJobResources == nil {
		t.Error("expected all use cases to be constructed")
	}
}

func TestStopJob_DelegatesToStopJobUseCase(t *testing.T) {
	a, fx := newFixture()

	resp := a.StopJob(stop_job.StopJobRequest{JobID: "job-1"})

	if resp.IsError {
		t.Errorf("expected success, got %q", resp.Message)
	}
	if fx.dataPlane.DeleteJobMethod.CallCount != 1 {
		t.Error("expected data plane DeleteJob to be called once")
	}
	if len(fx.dataPlane.DeleteJobMethod.Inputs) != 1 ||
		fx.dataPlane.DeleteJobMethod.Inputs[0] != "job-1" {
		t.Errorf("expected data plane job ID job-1")
	}
}

func TestGetJobs_DelegatesToGetJobsUseCase(t *testing.T) {
	a, fx := newFixture()

	resp := a.GetJobs()

	if resp.IsError {
		t.Errorf("expected success, got %q", resp.Message)
	}
	if fx.dataPlane.GetAllJobsMethod.CallCount != 1 {
		t.Error("expected data plane GetAllJobs to be called once")
	}
	if fx.serviceRepo.UpdateMethod.CallCount != 1 {
		t.Error("expected service repo UpdateWithDataPlane to be called once")
	}
}

func TestGetJobLogs_DelegatesToGetJobLogsUseCase(t *testing.T) {
	a, fx := newFixture()

	a.GetJobLogs(get_job_logs.GetJobLogsRequest{JobId: "job-1"})

	if fx.dataPlane.GetJobLogsMethod.CallCount != 1 {
		t.Error("expected data plane GetJobLogs to be called once")
	}
}

func TestGetJobResources_DelegatesToGetJobResourcesUseCase(t *testing.T) {
	a, fx := newFixture()

	a.GetJobResources(get_job_resources.GetJobResourcesRequest{JobId: "job-1"})

	if fx.dataPlane.GetJobResourcesMethod.CallCount != 1 {
		t.Error("expected data plane GetJobResources to be called once")
	}
}

func TestStartJob_RejectsInvalidRequestWithoutTouchingInfrastructure(t *testing.T) {
	a, fx := newFixture()

	resp, err := a.StartJob(start_job.StartJobRequest{})

	if err != nil {
		t.Errorf("expected nil error, got %v", err)
	}
	if !resp.IsError {
		t.Error("expected an error response for an empty request")
	}
	if fx.codeRepo.SaveMethod.CallCount != 0 || fx.dataPlane.StartJobMethod.CallCount != 0 {
		t.Error("expected no infrastructure calls for an invalid request")
	}
}

func TestNew_ConstructsResetUseCase(t *testing.T) {
	built, _ := newFixture()

	a, ok := built.(*app)
	if !ok {
		t.Fatalf("expected New to return *app, got %T", built)
	}

	if a.reset == nil {
		t.Fatal("expected reset use case to be constructed")
	}
}

func TestReset_DelegatesToCleanUseCase(t *testing.T) {
	a, fx := newFixture()

	err := a.Reset()

	if err != nil {
		t.Fatalf("expected nil error, got %v", err)
	}

	if fx.dataPlane.DeleteAllJobsMethod.CallCount != 1 {
		t.Errorf(
			"expected DataPlane.DeleteAllJobs called once, got %d",
			fx.dataPlane.DeleteAllJobsMethod.CallCount,
		)
	}

	if fx.codeRepo.DeleteAllCodeFilesMethod.CallCount != 1 {
		t.Errorf(
			"expected CodeRepository.DeleteAllCodeFiles called once, got %d",
			fx.codeRepo.DeleteAllCodeFilesMethod.CallCount,
		)
	}

	if fx.serviceRepo.DeleteAllMethod.CallCount != 1 {
		t.Errorf(
			"expected ServiceRepository.DeleteAll called once, got %d",
			fx.serviceRepo.DeleteAllMethod.CallCount,
		)
	}
}
