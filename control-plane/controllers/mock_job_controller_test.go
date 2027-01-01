package controllers

import (
	"net/http"
	"net/http/httptest"
	"testing"
)

func TestMockJobController_StartJob(t *testing.T) {
	m := &MockJobController{}
	rec := httptest.NewRecorder()
	req := httptest.NewRequest(http.MethodPost, "/jobs", nil)

	m.StartJob(rec, req)

	if !m.StartJobMock.Called || m.StartJobMock.CallCount != 1 {
		t.Fatalf("expected StartJobMock called once, got count=%d", m.StartJobMock.CallCount)
	}
	if m.StartJobMock.Inputs[0].W != rec || m.StartJobMock.Inputs[0].R != req {
		t.Errorf("expected input (rec, req), got %+v", m.StartJobMock.Inputs[0])
	}
}

func TestMockJobController_StopJob(t *testing.T) {
	m := &MockJobController{}
	rec := httptest.NewRecorder()
	req := httptest.NewRequest(http.MethodDelete, "/jobs/job-1", nil)

	m.StopJob(rec, req)

	if !m.StopJobMock.Called || m.StopJobMock.CallCount != 1 {
		t.Fatalf("expected StopJobMock called once, got count=%d", m.StopJobMock.CallCount)
	}
	if m.StopJobMock.Inputs[0].W != rec || m.StopJobMock.Inputs[0].R != req {
		t.Errorf("expected input (rec, req), got %+v", m.StopJobMock.Inputs[0])
	}
}

func TestMockJobController_GetJobs(t *testing.T) {
	m := &MockJobController{}
	rec := httptest.NewRecorder()
	req := httptest.NewRequest(http.MethodGet, "/jobs", nil)

	m.GetJobs(rec, req)

	if !m.GetJobsMock.Called || m.GetJobsMock.CallCount != 1 {
		t.Fatalf("expected GetJobsMock called once, got count=%d", m.GetJobsMock.CallCount)
	}
	if m.GetJobsMock.Inputs[0].W != rec || m.GetJobsMock.Inputs[0].R != req {
		t.Errorf("expected input (rec, req), got %+v", m.GetJobsMock.Inputs[0])
	}
}

func TestMockJobController_GetJobLogs(t *testing.T) {
	m := &MockJobController{}
	rec := httptest.NewRecorder()
	req := httptest.NewRequest(http.MethodGet, "/jobs/job-1/logs", nil)

	m.GetJobLogs(rec, req)

	if !m.GetJobLogsMock.Called || m.GetJobLogsMock.CallCount != 1 {
		t.Fatalf("expected GetJobLogsMock called once, got count=%d", m.GetJobLogsMock.CallCount)
	}
	if m.GetJobLogsMock.Inputs[0].W != rec || m.GetJobLogsMock.Inputs[0].R != req {
		t.Errorf("expected input (rec, req), got %+v", m.GetJobLogsMock.Inputs[0])
	}
}

func TestMockJobController_GetJobResources(t *testing.T) {
	m := &MockJobController{}
	rec := httptest.NewRecorder()
	req := httptest.NewRequest(http.MethodGet, "/jobs/job-1/resources", nil)

	m.GetJobResources(rec, req)

	if !m.GetJobResourcesMock.Called || m.GetJobResourcesMock.CallCount != 1 {
		t.Fatalf("expected GetJobResourcesMock called once, got count=%d", m.GetJobResourcesMock.CallCount)
	}
	if m.GetJobResourcesMock.Inputs[0].W != rec || m.GetJobResourcesMock.Inputs[0].R != req {
		t.Errorf("expected input (rec, req), got %+v", m.GetJobResourcesMock.Inputs[0])
	}
}

func TestMockJobController_Clean(t *testing.T) {
	m := &MockJobController{}
	rec := httptest.NewRecorder()
	req := httptest.NewRequest(http.MethodDelete, "/reset", nil)

	m.Clean(rec, req)

	if !m.CleanMock.Called || m.CleanMock.CallCount != 1 {
		t.Fatalf("expected CleanMock called once, got count=%d", m.CleanMock.CallCount)
	}

	if m.CleanMock.Inputs[0].W != rec || m.CleanMock.Inputs[0].R != req {
		t.Errorf("expected input (rec, req), got %+v", m.CleanMock.Inputs[0])
	}
}
