package app

import (
	"errors"
	"reflect"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_job_resources"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/get_jobs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/start_job"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/applications/stop_job"
)

// Compile-time check ensuring MockApp satisfies IApp.
var _ IApp = (*MockApp)(nil)

func TestMockApp_StartJob(t *testing.T) {
	m := &MockApp{}
	req := start_job.StartJobRequest{}
	expectedResp := start_job.StartJobResponse{IsError: true}
	expectedErr := errors.New("start failed")

	m.StartJobMock.ReturnValue = expectedResp
	m.StartJobMock.Err = expectedErr

	resp, err := m.StartJob(req)

	if !m.StartJobMock.Called || m.StartJobMock.CallCount != 1 {
		t.Fatalf("expected StartJobMock called once, got count=%d", m.StartJobMock.CallCount)
	}
	if !reflect.DeepEqual(m.StartJobMock.Inputs[0], req) {
		t.Errorf("expected input %+v, got %+v", req, m.StartJobMock.Inputs[0])
	}
	if !reflect.DeepEqual(resp, expectedResp) {
		t.Errorf("expected response %+v, got %+v", expectedResp, resp)
	}
	if !errors.Is(err, expectedErr) {
		t.Errorf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockApp_StopJob(t *testing.T) {
	m := &MockApp{}
	req := stop_job.StopJobRequest{JobID: "job-123"}
	expectedResp := stop_job.StopJobResponseSuccess()

	m.StopJobMock.ReturnValue = expectedResp

	resp := m.StopJob(req)

	if !m.StopJobMock.Called || m.StopJobMock.CallCount != 1 {
		t.Fatalf("expected StopJobMock called once, got count=%d", m.StopJobMock.CallCount)
	}
	if m.StopJobMock.Inputs[0] != req {
		t.Errorf("expected input %+v, got %+v", req, m.StopJobMock.Inputs[0])
	}
	if resp != expectedResp {
		t.Errorf("expected response %+v, got %+v", expectedResp, resp)
	}
}

func TestMockApp_GetJobs(t *testing.T) {
	m := &MockApp{}
	expectedResp := get_jobs.GetJobsResponse{IsError: true}

	m.GetJobsMock.ReturnValue = expectedResp

	resp := m.GetJobs()

	if !m.GetJobsMock.Called || m.GetJobsMock.CallCount != 1 {
		t.Fatalf("expected GetJobsMock called once, got count=%d", m.GetJobsMock.CallCount)
	}
	if len(m.GetJobsMock.Inputs) != 1 || m.GetJobsMock.Inputs[0] != (struct{}{}) {
		t.Errorf("expected empty struct input, got %+v", m.GetJobsMock.Inputs)
	}
	if !reflect.DeepEqual(resp, expectedResp) {
		t.Errorf("expected response %+v, got %+v", expectedResp, resp)
	}
}

func TestMockApp_GetJobLogs(t *testing.T) {
	m := &MockApp{}
	req := get_job_logs.GetJobLogsRequest{JobId: "job-456"}
	expectedResp := get_job_logs.GetJobLogsResponse{IsError: true}

	m.GetJobLogsMock.ReturnValue = expectedResp

	resp := m.GetJobLogs(req)

	if !m.GetJobLogsMock.Called || m.GetJobLogsMock.CallCount != 1 {
		t.Fatalf("expected GetJobLogsMock called once, got count=%d", m.GetJobLogsMock.CallCount)
	}
	if !reflect.DeepEqual(m.GetJobLogsMock.Inputs[0], req) {
		t.Errorf("expected input %+v, got %+v", req, m.GetJobLogsMock.Inputs[0])
	}
	if !reflect.DeepEqual(resp, expectedResp) {
		t.Errorf("expected response %+v, got %+v", expectedResp, resp)
	}
}

func TestMockApp_GetJobResources(t *testing.T) {
	m := &MockApp{}
	req := get_job_resources.GetJobResourcesRequest{JobId: "job-789"}
	expectedResp := get_job_resources.GetJobResourcesResponse{IsError: true}

	m.GetJobResourcesMock.ReturnValue = expectedResp

	resp := m.GetJobResources(req)

	if !m.GetJobResourcesMock.Called || m.GetJobResourcesMock.CallCount != 1 {
		t.Fatalf("expected GetJobResourcesMock called once, got count=%d", m.GetJobResourcesMock.CallCount)
	}
	if !reflect.DeepEqual(m.GetJobResourcesMock.Inputs[0], req) {
		t.Errorf("expected input %+v, got %+v", req, m.GetJobResourcesMock.Inputs[0])
	}
	if !reflect.DeepEqual(resp, expectedResp) {
		t.Errorf("expected response %+v, got %+v", expectedResp, resp)
	}
}

func TestMockApp_Reset(t *testing.T) {
	m := &MockApp{}

	err := m.Reset()

	if err != nil {
		t.Fatalf("expected nil error, got %v", err)
	}

	if !m.CleanMock.Called || m.CleanMock.CallCount != 1 {
		t.Fatalf("expected CleanMock called once, got count=%d", m.CleanMock.CallCount)
	}

	if len(m.CleanMock.Inputs) != 1 || m.CleanMock.Inputs[0] != (struct{}{}) {
		t.Errorf("expected empty struct input, got %+v", m.CleanMock.Inputs)
	}
}

func TestMockApp_ResetReturnsError(t *testing.T) {
	m := &MockApp{}
	expectedErr := errors.New("clean failed")
	m.CleanMock.Err = expectedErr

	err := m.Reset()

	if !errors.Is(err, expectedErr) {
		t.Errorf("expected error %v, got %v", expectedErr, err)
	}

	if !m.CleanMock.Called || m.CleanMock.CallCount != 1 {
		t.Errorf("expected CleanMock called once, got count=%d", m.CleanMock.CallCount)
	}
}
