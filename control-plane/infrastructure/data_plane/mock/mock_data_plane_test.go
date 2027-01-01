package data_plane

import (
	"errors"
	"reflect"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
)

func TestMockDataPlane_StartJob(t *testing.T) {
	input := service.Service{}
	mock := &MockDataPlane{}

	err := mock.StartJob(input)

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !mock.StartJobMethod.Called {
		t.Fatal("expected StartJobMethod to be called")
	}

	if mock.StartJobMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.StartJobMethod.CallCount)
	}

	if !reflect.DeepEqual(mock.StartJobMethod.Inputs[0], input) {
		t.Fatal("unexpected StartJob input")
	}
}

func TestMockDataPlane_StartJobError(t *testing.T) {
	expectedErr := errors.New("start job failed")
	mock := &MockDataPlane{}
	mock.StartJobMethod.Err = expectedErr

	err := mock.StartJob(service.Service{})

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if !mock.StartJobMethod.Called {
		t.Fatal("expected StartJobMethod to be called")
	}
}

func TestMockDataPlane_StartJobCallback(t *testing.T) {
	expectedErr := errors.New("callback failed")
	mock := &MockDataPlane{}

	mock.StartJobMethod.Callback = func(input service.Service) (struct{}, error) {
		return struct{}{}, expectedErr
	}

	err := mock.StartJob(service.Service{})

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockDataPlane_GetJobLogs(t *testing.T) {
	expected := job_logs.JobLogs{}
	mock := &MockDataPlane{}
	mock.GetJobLogsMethod.ReturnValue = expected

	result, err := mock.GetJobLogs("job-123")

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !reflect.DeepEqual(result, expected) {
		t.Fatalf("expected logs %+v, got %+v", expected, result)
	}

	if !mock.GetJobLogsMethod.Called {
		t.Fatal("expected GetJobLogsMethod to be called")
	}

	if mock.GetJobLogsMethod.Inputs[0] != "job-123" {
		t.Fatalf("expected job ID job-123, got %s", mock.GetJobLogsMethod.Inputs[0])
	}
}

func TestMockDataPlane_GetJobLogsError(t *testing.T) {
	expectedErr := errors.New("get logs failed")
	mock := &MockDataPlane{}
	mock.GetJobLogsMethod.Err = expectedErr

	_, err := mock.GetJobLogs("job-123")

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockDataPlane_GetJobResources(t *testing.T) {
	expected := resource.Resource{}
	mock := &MockDataPlane{}
	mock.GetJobResourcesMethod.ReturnValue = expected

	result, err := mock.GetJobResources("job-123")

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !reflect.DeepEqual(result, expected) {
		t.Fatalf("expected resource %+v, got %+v", expected, result)
	}

	if !mock.GetJobResourcesMethod.Called {
		t.Fatal("expected GetJobResourcesMethod to be called")
	}

	if mock.GetJobResourcesMethod.Inputs[0] != "job-123" {
		t.Fatalf("expected job ID job-123, got %s", mock.GetJobResourcesMethod.Inputs[0])
	}
}

func TestMockDataPlane_GetJobResourcesError(t *testing.T) {
	expectedErr := errors.New("get resources failed")
	mock := &MockDataPlane{}
	mock.GetJobResourcesMethod.Err = expectedErr

	_, err := mock.GetJobResources("job-123")

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockDataPlane_DeleteJob(t *testing.T) {
	mock := &MockDataPlane{}

	err := mock.DeleteJob("job-123")

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !mock.DeleteJobMethod.Called {
		t.Fatal("expected DeleteJobMethod to be called")
	}

	if mock.DeleteJobMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.DeleteJobMethod.CallCount)
	}

	if mock.DeleteJobMethod.Inputs[0] != "job-123" {
		t.Fatalf("expected job ID job-123, got %s", mock.DeleteJobMethod.Inputs[0])
	}
}

func TestMockDataPlane_DeleteJobError(t *testing.T) {
	expectedErr := errors.New("delete job failed")
	mock := &MockDataPlane{}
	mock.DeleteJobMethod.Err = expectedErr

	err := mock.DeleteJob("job-123")

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockDataPlane_GetAllJobs(t *testing.T) {
	expected := []service.Service{
		{},
		{},
	}

	mock := &MockDataPlane{}
	mock.GetAllJobsMethod.ReturnValue = expected

	result, err := mock.GetAllJobs()

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !reflect.DeepEqual(result, expected) {
		t.Fatalf("expected jobs %+v, got %+v", expected, result)
	}

	if !mock.GetAllJobsMethod.Called {
		t.Fatal("expected GetAllJobsMethod to be called")
	}

	if mock.GetAllJobsMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.GetAllJobsMethod.CallCount)
	}
}

func TestMockDataPlane_GetAllJobsError(t *testing.T) {
	expectedErr := errors.New("get all jobs failed")
	mock := &MockDataPlane{}
	mock.GetAllJobsMethod.Err = expectedErr

	_, err := mock.GetAllJobs()

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockDataPlane_DeleteAllJobs(t *testing.T) {
	mock := &MockDataPlane{}

	err := mock.DeleteAllJobs()

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !mock.DeleteAllJobsMethod.Called {
		t.Fatal("expected DeleteAllJobsMethod to be called")
	}

	if mock.DeleteAllJobsMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.DeleteAllJobsMethod.CallCount)
	}
}

func TestMockDataPlane_DeleteAllJobsError(t *testing.T) {
	expectedErr := errors.New("delete all jobs failed")
	mock := &MockDataPlane{}
	mock.DeleteAllJobsMethod.Err = expectedErr

	err := mock.DeleteAllJobs()

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if !mock.DeleteAllJobsMethod.Called {
		t.Fatal("expected DeleteAllJobsMethod to be called")
	}
}

func TestMockDataPlane_DeleteAllJobsCallback(t *testing.T) {
	expectedErr := errors.New("callback failed")
	mock := &MockDataPlane{}

	mock.DeleteAllJobsMethod.Callback = func(input struct{}) (struct{}, error) {
		return struct{}{}, expectedErr
	}

	err := mock.DeleteAllJobs()

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if !mock.DeleteAllJobsMethod.Called {
		t.Fatal("expected DeleteAllJobsMethod to be called")
	}
}
