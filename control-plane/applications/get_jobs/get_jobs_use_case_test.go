package get_jobs

import (
	"errors"
	"reflect"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/repository"
)

// Mock repository

type MockServiceRepository struct {
	updatedServices  []service.Service
	updateError      error
	receivedServices []service.Service
	updateCalled     bool
}

func (m *MockServiceRepository) Create(s service.Service) error {
	return nil
}

func (m *MockServiceRepository) Get(id string) (service.Service, error) {
	return service.Service{}, nil
}

func (m *MockServiceRepository) GetAll() ([]service.Service, error) {
	return nil, nil
}

func (m *MockServiceRepository) Delete(id string) error {
	return nil
}

func (m *MockServiceRepository) UpdateWithDataPlane(
	services []service.Service,
) ([]service.Service, error) {
	m.updateCalled = true
	m.receivedServices = services

	return m.updatedServices, m.updateError
}

// Mock Data Plane

type MockDataPlane struct {
	jobs []service.Service
	err  error
}

func (m *MockDataPlane) StartJob(s service.Service) error {
	return nil
}

func (m *MockDataPlane) GetJobLogs(jobId string) (job_logs.JobLogs, error) {
	return job_logs.JobLogs{}, nil
}

func (m *MockDataPlane) GetJobResources(jobId string) (resource.Resource, error) {
	return resource.Resource{}, nil
}

func (m *MockDataPlane) DeleteJob(jobId string) error {
	return nil
}

func (m *MockDataPlane) GetAllJobs() ([]service.Service, error) {
	return m.jobs, m.err
}

// Verify mocks implement the interfaces

var _ repository.IServiceRepository = (*MockServiceRepository)(nil)
var _ application.IDataPlane = (*MockDataPlane)(nil)

// Tests

func TestGetJobsUseCase_DataPlaneError(t *testing.T) {
	dataPlaneErr := errors.New("data plane unavailable")

	repo := &MockServiceRepository{}
	dataPlane := &MockDataPlane{
		err: dataPlaneErr,
	}

	useCase := GetJobsUseCase{
		serviceRepo: repo,
		dataPlane:   dataPlane,
	}

	got := useCase.execute()
	want := GetJobsResponseError(dataPlaneErr.Error())

	if !reflect.DeepEqual(got, want) {
		t.Errorf("execute() = %+v, want %+v", got, want)
	}

	if repo.updateCalled {
		t.Error("repository should not be updated when Data Plane returns an error")
	}
}

func TestGetJobsUseCase_RepositoryError(t *testing.T) {
	repoErr := errors.New("repository update failed")

	dataPlaneJobs := []service.Service{
		{ID: "job-1", Name: "test-job"},
	}

	repo := &MockServiceRepository{
		updateError: repoErr,
	}

	dataPlane := &MockDataPlane{
		jobs: dataPlaneJobs,
	}

	useCase := GetJobsUseCase{
		serviceRepo: repo,
		dataPlane:   dataPlane,
	}

	got := useCase.execute()
	want := GetJobsResponseError(repoErr.Error())

	if !reflect.DeepEqual(got, want) {
		t.Errorf("execute() = %+v, want %+v", got, want)
	}

	if !repo.updateCalled {
		t.Error("repository should be updated when Data Plane succeeds")
	}

	if !reflect.DeepEqual(repo.receivedServices, dataPlaneJobs) {
		t.Errorf(
			"repository received %v, want %v",
			repo.receivedServices,
			dataPlaneJobs,
		)
	}
}

func TestGetJobsUseCase_Success(t *testing.T) {
	dataPlaneJobs := []service.Service{
		{ID: "job-1", Name: "test-job"},
	}

	updatedServices := []service.Service{
		{ID: "job-1", Name: "updated-job"},
	}

	repo := &MockServiceRepository{
		updatedServices: updatedServices,
	}

	dataPlane := &MockDataPlane{
		jobs: dataPlaneJobs,
	}

	useCase := GetJobsUseCase{
		serviceRepo: repo,
		dataPlane:   dataPlane,
	}

	got := useCase.execute()
	want := GetJobsResponseSuccess(updatedServices)

	if !reflect.DeepEqual(got, want) {
		t.Errorf("execute() = %+v, want %+v", got, want)
	}

	if !repo.updateCalled {
		t.Error("repository should be updated on success")
	}

	if !reflect.DeepEqual(repo.receivedServices, dataPlaneJobs) {
		t.Errorf(
			"repository received %v, want %v",
			repo.receivedServices,
			dataPlaneJobs,
		)
	}
}
