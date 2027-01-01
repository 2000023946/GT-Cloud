package controllers

import (
	"net/http"
)

type IJobController interface {
	StartJob(w http.ResponseWriter, r *http.Request)
	StopJob(w http.ResponseWriter, r *http.Request)
	GetJobs(w http.ResponseWriter, r *http.Request)
	GetJobLogs(w http.ResponseWriter, r *http.Request)
	GetJobResources(w http.ResponseWriter, r *http.Request)
	Clean(w http.ResponseWriter, r *http.Request)
}
