package data_plane

import (
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/mock_method"
)

type MockDataPlane struct {
	StartJobMethod        mock_method.MockMethod[service.Service, struct{}]
	GetJobLogsMethod      mock_method.MockMethod[string, job_logs.JobLogs]
	GetJobResourcesMethod mock_method.MockMethod[string, resource.Resource]
	DeleteJobMethod       mock_method.MockMethod[string, struct{}]
	GetAllJobsMethod      mock_method.MockMethod[struct{}, []service.Service]
	DeleteAllJobsMethod   mock_method.MockMethod[struct{}, struct{}]
}

func (m *MockDataPlane) StartJob(s service.Service) error {
	_, err := m.StartJobMethod.Execute(s)
	return err
}

func (m *MockDataPlane) GetJobLogs(jobId string) (job_logs.JobLogs, error) {
	return m.GetJobLogsMethod.Execute(jobId)
}

func (m *MockDataPlane) GetJobResources(jobId string) (resource.Resource, error) {
	return m.GetJobResourcesMethod.Execute(jobId)
}

func (m *MockDataPlane) DeleteJob(jobId string) error {
	_, err := m.DeleteJobMethod.Execute(jobId)
	return err
}

func (m *MockDataPlane) GetAllJobs() ([]service.Service, error) {
	return m.GetAllJobsMethod.Execute(struct{}{})
}
func (m *MockDataPlane) DeleteAllJobs() error {
	_, err := m.DeleteAllJobsMethod.Execute(struct{}{})
	return err
}
