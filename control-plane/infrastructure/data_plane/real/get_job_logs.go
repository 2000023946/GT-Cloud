package data_plane

import (
	"fmt"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

type GetJobLogsResponse struct {
	IsError bool   `json:"is_error"`
	Message string `json:"message"`
	Stdout  string `json:"stdout"`
	Stderr  string `json:"stderr"`
	Error   any    `json:"error"`
}

type getJobLogs struct {
	client *dataPlaneClient
}

func newGetJobLogs(client *dataPlaneClient) *getJobLogs {
	return &getJobLogs{client: client}
}

func (g *getJobLogs) execute(jobID string) (job_logs.JobLogs, error) {
	url := g.client.endpoint() + "/job_logs/" + jobID

	result, err := g.client.httpAdapter.Get(url)
	if err != nil {
		return job_logs.JobLogs{}, fmt.Errorf("failed to fetch job logs: %w", err)
	}

	if result.StatusCode < 200 || result.StatusCode >= 300 {
		return job_logs.JobLogs{}, &application.DataPlaneError{
			StatusCode: result.StatusCode,
			Body:       string(result.Body),
		}
	}

	var response GetJobLogsResponse
	if err := g.client.jsonAdapter.Unmarshal(result.Body, &response); err != nil {
		return job_logs.JobLogs{}, fmt.Errorf("failed to unmarshal job logs: %w", err)
	}

	if response.IsError {
		return job_logs.JobLogs{}, fmt.Errorf("data plane error: %s", response.Message)
	}

	return job_logs.JobLogs{
		Stdout: response.Stdout,
		Stderr: response.Stderr,
	}, nil
}
