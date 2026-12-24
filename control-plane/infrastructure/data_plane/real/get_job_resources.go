package data_plane

import (
	"fmt"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
)

type GetJobResourcesResponse struct {
	CPUUsage    float32 `json:"cpu_usage"`
	MemoryUsage float32 `json:"memory_usage"`
	IsError     bool    `json:"is_error"`
	Message     string  `json:"message"`
	Error       any     `json:"error"`
}

type getJobResources struct {
	client *dataPlaneClient
}

func newGetJobResources(client *dataPlaneClient) *getJobResources {
	return &getJobResources{client: client}
}

func (g *getJobResources) execute(jobID string) (resource.Resource, error) {
	url := g.client.endpoint() + "/job_resources/" + jobID

	result, err := g.client.httpAdapter.Get(url)
	if err != nil {
		return resource.Resource{}, fmt.Errorf("failed to fetch job resources: %w", err)
	}

	if result.StatusCode < 200 || result.StatusCode >= 300 {
		return resource.Resource{}, fmt.Errorf(
			"get job resources failed: HTTP %d: %s",
			result.StatusCode,
			string(result.Body),
		)
	}

	var response GetJobResourcesResponse
	if err := g.client.jsonAdapter.Unmarshal(result.Body, &response); err != nil {
		return resource.Resource{}, fmt.Errorf("failed to unmarshal job resources: %w", err)
	}

	if response.IsError {
		return resource.Resource{}, fmt.Errorf("data plane error: %s", response.Message)
	}

	return resource.Resource{
		CPU:    response.CPUUsage,
		Memory: response.MemoryUsage,
	}, nil
}
