package data_plane

import (
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

type DataPlane struct {
	startJob        *startJob
	getJobLogs      *getJobLogs
	getJobResources *getJobResources
	getAllJobs      *getAllJobs
	deleteJob       *deleteJob
	deleteAllJobs   *DeleteAllJobs
}

func New(
	baseURL string,
	jsonAdapter application.IJsonAdapter,
	httpAdapter application.IHttpAdapter,
	diskManager application.IDiskManager,
) *DataPlane {
	client := newDataPlaneClient(baseURL, jsonAdapter, httpAdapter)

	return &DataPlane{
		startJob:        newStartJob(client, diskManager),
		getJobLogs:      newGetJobLogs(client),
		getJobResources: newGetJobResources(client),
		getAllJobs:      newGetAllJobs(client),
		deleteJob:       newDeleteJob(client),
		deleteAllJobs:   newDeleteAllJobs(client),
	}
}

func (d *DataPlane) StartJob(s service.Service) error {
	return d.startJob.execute(s)
}

func (d *DataPlane) GetJobLogs(jobID string) (job_logs.JobLogs, error) {
	return d.getJobLogs.execute(jobID)
}

func (d *DataPlane) GetJobResources(jobID string) (resource.Resource, error) {
	return d.getJobResources.execute(jobID)
}

func (d *DataPlane) GetAllJobs() ([]service.Service, error) {
	return d.getAllJobs.execute()
}

func (d *DataPlane) DeleteJob(jobID string) error {
	return d.deleteJob.execute(jobID)
}

func (d *DataPlane) DeleteAllJobs() error {
	return d.deleteAllJobs.execute()
}
