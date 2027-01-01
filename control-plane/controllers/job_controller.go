package controllers

import (
	"net/http"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/app"
	clean_controller "github.gatech.edu/mabucar3/GT-Cloud/control-plane/controllers/clean"
	get_job_logs_controller "github.gatech.edu/mabucar3/GT-Cloud/control-plane/controllers/get_job_logs"
	get_job_resources_controller "github.gatech.edu/mabucar3/GT-Cloud/control-plane/controllers/get_job_resources"
	get_jobs_controller "github.gatech.edu/mabucar3/GT-Cloud/control-plane/controllers/get_jobs"
	start_job_controller "github.gatech.edu/mabucar3/GT-Cloud/control-plane/controllers/start_job"
	stop_job_controller "github.gatech.edu/mabucar3/GT-Cloud/control-plane/controllers/stop_job"
)

type JobController struct {
	app app.IApp
}

func NewJobController(app app.IApp) *JobController {
	return &JobController{app: app}
}

func (c *JobController) StartJob(w http.ResponseWriter, r *http.Request) {
	start_job_controller.StartJob(c.app, w, r)
}

func (c *JobController) StopJob(w http.ResponseWriter, r *http.Request) {
	stop_job_controller.StopJob(c.app, w, r)
}

func (c *JobController) GetJobs(w http.ResponseWriter, r *http.Request) {
	get_jobs_controller.GetJobs(c.app, w, r)
}

func (c *JobController) GetJobLogs(w http.ResponseWriter, r *http.Request) {
	get_job_logs_controller.GetJobLogsController(c.app, w, r)
}

func (c *JobController) GetJobResources(w http.ResponseWriter, r *http.Request) {
	get_job_resources_controller.GetJobResourcesController(c.app, w, r)
}

func (c *JobController) Clean(w http.ResponseWriter, r *http.Request) {
	clean_controller.CleanController(c.app, w, r)
}
