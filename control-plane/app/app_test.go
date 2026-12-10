package app

import (
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_resources"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/start_job"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/stop_job"
	code_repository "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/code_repository/mock"
	data_plane "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/data_plane/mock"
	service_repository "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/service_repository/mock"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/repository"
)

// fakeBootstrap satisfies bootstrap.Bootstrap and hands out mocks.
type fakeBootstrap struct {
	dataPlane   *data_plane.MockDataPlane
	serviceRepo *service_repository.MockServiceRepository
	codeRepo    *code_repository.MockCodeRepository

	dataPlaneCalls, serviceRepoCalls, codeRepoCalls int
}

func (f *fakeBootstrap) DataPlane() application.IDataPlane {
	f.dataPlaneCalls++
	return f.dataPlane
}
func (f *fakeBootstrap) ServiceRepository() repository.IServiceRepository {
	f.serviceRepoCalls++
	return f.serviceRepo
}
func (f *fakeBootstrap) CodeRepository() repository.ICodeRepository {
	f.codeRepoCalls++
	return f.codeRepo
}

func newFixture() (IApp, *fakeBootstrap) {
	fb := &fakeBootstrap{
		dataPlane:   &data_plane.MockDataPlane{},
		serviceRepo: &service_repository.MockServiceRepository{},
		codeRepo:    &code_repository.MockCodeRepository{},
	}
	return New(fb), fb
}

func TestNew_ReadsEachDependencyOnceAndBuildsAllUseCases(t *testing.T) {
	built, fb := newFixture()
	a, ok := built.(*app)
	if !ok {
		t.Fatalf("expected New to return *app, got %T", built)
	}

	if fb.dataPlaneCalls != 1 || fb.serviceRepoCalls != 1 || fb.codeRepoCalls != 1 {
		t.Errorf("expected each getter called once, got dp=%d sr=%d cr=%d",
			fb.dataPlaneCalls, fb.serviceRepoCalls, fb.codeRepoCalls)
	}
	if a.startJob == nil || a.stopJob == nil || a.getJobs == nil ||
		a.getJobLogs == nil || a.getJobResources == nil {
		t.Error("expected all use cases to be constructed")
	}
}

func TestStopJob_DelegatesToStopJobUseCase(t *testing.T) {
	a, fb := newFixture()

	resp := a.StopJob(stop_job.StopJobRequest{JobID: "job-1"})

	if resp.IsError {
		t.Errorf("expected success, got %q", resp.Message)
	}
	if fb.dataPlane.DeleteJobMethod.CallCount != 1 {
		t.Error("expected data plane DeleteJob to be called once")
	}
	if len(fb.dataPlane.DeleteJobMethod.Inputs) != 1 ||
		fb.dataPlane.DeleteJobMethod.Inputs[0] != "job-1" {
		t.Errorf("expected data plane job ID job-1")
	}
}

func TestGetJobs_DelegatesToGetJobsUseCase(t *testing.T) {
	a, fb := newFixture()

	resp := a.GetJobs()

	if resp.IsError {
		t.Errorf("expected success, got %q", resp.Message)
	}
	if fb.dataPlane.GetAllJobsMethod.CallCount != 1 {
		t.Error("expected data plane GetAllJobs to be called once")
	}
	if fb.serviceRepo.UpdateMethod.CallCount != 1 {
		t.Error("expected service repo UpdateWithDataPlane to be called once")
	}
}

func TestGetJobLogs_DelegatesToGetJobLogsUseCase(t *testing.T) {
	a, fb := newFixture()

	a.GetJobLogs(get_job_logs.GetJobLogsRequest{JobId: "job-1"})

	if fb.dataPlane.GetJobLogsMethod.CallCount != 1 {
		t.Error("expected data plane GetJobLogs to be called once")
	}
}

func TestGetJobResources_DelegatesToGetJobResourcesUseCase(t *testing.T) {
	a, fb := newFixture()

	a.GetJobResources(get_job_resources.GetJobResourcesRequest{JobId: "job-1"})

	if fb.dataPlane.GetJobResourcesMethod.CallCount != 1 {
		t.Error("expected data plane GetJobResources to be called once")
	}
}

func TestStartJob_RejectsInvalidRequestWithoutTouchingInfrastructure(t *testing.T) {
	a, fb := newFixture()

	resp, err := a.StartJob(start_job.StartJobRequest{})

	if err != nil {
		t.Errorf("expected nil error, got %v", err)
	}
	if !resp.IsError {
		t.Error("expected an error response for an empty request")
	}
	if fb.codeRepo.SaveMethod.CallCount != 0 || fb.dataPlane.StartJobMethod.CallCount != 0 {
		t.Error("expected no infrastructure calls for an invalid request")
	}
}
