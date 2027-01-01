package app

import (
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/clean"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_resources"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_jobs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/start_job"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/stop_job"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/bootstrap"
)

type IApp interface {
	StartJob(request start_job.StartJobRequest) (start_job.StartJobResponse, error)
	StopJob(request stop_job.StopJobRequest) stop_job.StopJobResponse
	GetJobs() get_jobs.GetJobsResponse
	GetJobLogs(request get_job_logs.GetJobLogsRequest) get_job_logs.GetJobLogsResponse
	GetJobResources(request get_job_resources.GetJobResourcesRequest) get_job_resources.GetJobResourcesResponse
	Reset() error
}

type app struct {
	startJob        *start_job.StartJobUseCase
	stopJob         *stop_job.StopJobUseCase
	getJobs         *get_jobs.GetJobsUseCase
	getJobLogs      *get_job_logs.GetJobLogsUseCase
	getJobResources *get_job_resources.GetJobResourcesUseCase
	reset           *clean.CleanUseCase
}

func New(b bootstrap.Bootstrap) IApp {
	dataPlane := b.DataPlane()
	serviceRepo := b.ServiceRepository()
	codeRepo := b.CodeRepository()

	return &app{
		startJob:        start_job.NewStartJobUseCase(codeRepo, serviceRepo, dataPlane),
		stopJob:         stop_job.NewStopJobUseCase(serviceRepo, dataPlane, codeRepo),
		getJobs:         get_jobs.NewGetJobsUseCase(serviceRepo, dataPlane),
		getJobLogs:      get_job_logs.NewGetJobLogsUseCase(dataPlane),
		getJobResources: get_job_resources.NewGetJobResourcesUseCase(serviceRepo, dataPlane),
		reset: &clean.CleanUseCase{
			DataPlane:    dataPlane,
			CodeStore:    codeRepo,
			ServiceStore: serviceRepo,
		},
	}
}

func (a *app) StartJob(request start_job.StartJobRequest) (start_job.StartJobResponse, error) {
	return a.startJob.Execute(request)
}

func (a *app) StopJob(request stop_job.StopJobRequest) stop_job.StopJobResponse {
	return a.stopJob.Execute(request)
}

func (a *app) GetJobs() get_jobs.GetJobsResponse {
	return a.getJobs.Execute()
}

func (a *app) GetJobLogs(request get_job_logs.GetJobLogsRequest) get_job_logs.GetJobLogsResponse {
	return a.getJobLogs.Execute(request)
}

func (a *app) GetJobResources(request get_job_resources.GetJobResourcesRequest) get_job_resources.GetJobResourcesResponse {
	return a.getJobResources.Create(request)
}

func (a *app) Reset() error {
	return a.reset.Execute()
}
