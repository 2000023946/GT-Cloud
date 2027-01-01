package controllers

import (
	"net/http"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/mock_method"
)

type HTTPHandlerInput struct {
	W http.ResponseWriter
	R *http.Request
}

type MockJobController struct {
	StartJobMock        mock_method.MockMethod[HTTPHandlerInput, struct{}]
	StopJobMock         mock_method.MockMethod[HTTPHandlerInput, struct{}]
	GetJobsMock         mock_method.MockMethod[HTTPHandlerInput, struct{}]
	GetJobLogsMock      mock_method.MockMethod[HTTPHandlerInput, struct{}]
	GetJobResourcesMock mock_method.MockMethod[HTTPHandlerInput, struct{}]
	CleanMock           mock_method.MockMethod[HTTPHandlerInput, struct{}]
}

// Compile-time check ensuring MockJobController implements IJobController

func (m *MockJobController) StartJob(w http.ResponseWriter, r *http.Request) {
	_, _ = m.StartJobMock.Execute(HTTPHandlerInput{W: w, R: r})
}

func (m *MockJobController) StopJob(w http.ResponseWriter, r *http.Request) {
	_, _ = m.StopJobMock.Execute(HTTPHandlerInput{W: w, R: r})
}

func (m *MockJobController) GetJobs(w http.ResponseWriter, r *http.Request) {
	_, _ = m.GetJobsMock.Execute(HTTPHandlerInput{W: w, R: r})
}

func (m *MockJobController) GetJobLogs(w http.ResponseWriter, r *http.Request) {
	_, _ = m.GetJobLogsMock.Execute(HTTPHandlerInput{W: w, R: r})
}

func (m *MockJobController) GetJobResources(w http.ResponseWriter, r *http.Request) {
	_, _ = m.GetJobResourcesMock.Execute(HTTPHandlerInput{W: w, R: r})
}
func (m *MockJobController) Clean(w http.ResponseWriter, r *http.Request) {
	_, _ = m.CleanMock.Execute(HTTPHandlerInput{W: w, R: r})
}
