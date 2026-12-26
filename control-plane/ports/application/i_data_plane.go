<<<<<<< HEAD
package application

import (
	"fmt"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
)

type DataPlaneError struct {
	StatusCode int
	Body       string
}

func (e *DataPlaneError) Error() string {
	return fmt.Sprintf(
		"data plane request failed: HTTP %d: %s",
		e.StatusCode,
		e.Body,
	)
}

type IDataPlane interface {
	StartJob(service service.Service) error
	GetJobLogs(jobId string) (job_logs.JobLogs, error)
	GetJobResources(jobId string) (resource.Resource, error)
	DeleteJob(jobId string) error
	GetAllJobs() ([]service.Service, error)
}
=======
package application

import (
	"fmt"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
)

type DataPlaneError struct {
	StatusCode int
	Body       string
}

func (e *DataPlaneError) Error() string {
	return fmt.Sprintf(
		"data plane request failed: HTTP %d: %s",
		e.StatusCode,
		e.Body,
	)
}

type IDataPlane interface {
	StartJob(service service.Service) error
	GetJobLogs(jobId string) (job_logs.JobLogs, error)
	GetJobResources(jobId string) (resource.Resource, error)
	DeleteJob(jobId string) error
	GetAllJobs() ([]service.Service, error)
}
>>>>>>> main
