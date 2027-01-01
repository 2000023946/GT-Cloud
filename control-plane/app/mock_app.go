package app // Or place in a shared mocks package (e.g., package mocks)

import (
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_resources"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_jobs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/start_job"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/stop_job"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/mock_method"
)

type MockApp struct {
	StartJobMock        mock_method.MockMethod[start_job.StartJobRequest, start_job.StartJobResponse]
	StopJobMock         mock_method.MockMethod[stop_job.StopJobRequest, stop_job.StopJobResponse]
	GetJobsMock         mock_method.MockMethod[struct{}, get_jobs.GetJobsResponse]
	GetJobLogsMock      mock_method.MockMethod[get_job_logs.GetJobLogsRequest, get_job_logs.GetJobLogsResponse]
	GetJobResourcesMock mock_method.MockMethod[get_job_resources.GetJobResourcesRequest, get_job_resources.GetJobResourcesResponse]
	CleanMock           mock_method.MockMethod[struct{}, struct{}]
}

func (m *MockApp) StartJob(request start_job.StartJobRequest) (start_job.StartJobResponse, error) {
	return m.StartJobMock.Execute(request)
}

func (m *MockApp) StopJob(request stop_job.StopJobRequest) stop_job.StopJobResponse {
	res, _ := m.StopJobMock.Execute(request)
	return res
}

func (m *MockApp) GetJobs() get_jobs.GetJobsResponse {
	res, _ := m.GetJobsMock.Execute(struct{}{})
	return res
}

func (m *MockApp) GetJobLogs(request get_job_logs.GetJobLogsRequest) get_job_logs.GetJobLogsResponse {
	res, _ := m.GetJobLogsMock.Execute(request)
	return res
}

func (m *MockApp) GetJobResources(request get_job_resources.GetJobResourcesRequest) get_job_resources.GetJobResourcesResponse {
	res, _ := m.GetJobResourcesMock.Execute(request)
	return res
}
func (m *MockApp) Reset() error {
	_, err := m.CleanMock.Execute(struct{}{})
	return err
}
