package data_plane

import (
	"fmt"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
)

type GetAllJobsResponse struct {
	Jobs    []string `json:"jobs"`
	IsError bool     `json:"is_error"`
	Message string   `json:"message"`
	Error   any      `json:"error"`
}

type getAllJobs struct {
	client *dataPlaneClient
}

func newGetAllJobs(client *dataPlaneClient) *getAllJobs {
	return &getAllJobs{client: client}
}

func (g *getAllJobs) execute() ([]service.Service, error) {
	result, err := g.client.httpAdapter.Get(g.client.endpoint() + "/jobs")
	if err != nil {
		return nil, fmt.Errorf("failed to get all jobs: %w", err)
	}

	if result.StatusCode < 200 || result.StatusCode >= 300 {
		return nil, fmt.Errorf(
			"get all jobs failed: HTTP %d: %s",
			result.StatusCode,
			string(result.Body),
		)
	}

	var response GetAllJobsResponse
	if err := g.client.jsonAdapter.Unmarshal(result.Body, &response); err != nil {
		return nil, fmt.Errorf("failed to unmarshal get all jobs: %w", err)
	}

	if response.IsError {
		return nil, fmt.Errorf("data plane error: %s", response.Message)
	}

	services := make([]service.Service, 0, len(response.Jobs))

	for _, jobID := range response.Jobs {
		services = append(services, service.Service{
			ID: jobID,
		})
	}

	return services, nil
}
