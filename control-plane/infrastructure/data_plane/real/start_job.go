package data_plane

import (
	"bytes"
	"encoding/json"
	"fmt"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

type StartJobRequest struct {
	ID          string      `json:"id"`
	Name        string      `json:"name"`
	CPU         float32     `json:"cpu"`
	Memory      float32     `json:"memory"`
	Path        string      `json:"path"`
	File        []int       `json:"file"`
	Command     string      `json:"command"`
	Environment [][2]string `json:"environment"`
}

type startJob struct {
	client      *dataPlaneClient
	diskManager application.IDiskManager
}

func newStartJob(
	client *dataPlaneClient,
	diskManager application.IDiskManager,
) *startJob {
	return &startJob{
		client:      client,
		diskManager: diskManager,
	}
}

func (s *startJob) execute(service service.Service) error {
	fileBytes, err := s.diskManager.ReadFile(service.App.CodePath)
	if err != nil {
		return fmt.Errorf("failed to read application file: %w", err)
	}

	fileContent := make([]int, len(fileBytes))
	for i, b := range fileBytes {
		fileContent[i] = int(b)
	}

	request := StartJobRequest{
		ID:          service.ID,
		Name:        service.Name,
		CPU:         service.Resources.CPU,
		Memory:      service.Resources.Memory,
		Path:        service.App.CodePath,
		File:        fileContent,
		Command:     service.App.Command,
		Environment: make([][2]string, 0),
	}

	payload, err := json.Marshal(request)
	if err != nil {
		return fmt.Errorf("failed to marshal start job request: %w", err)
	}

	result, err := s.client.httpAdapter.Post(
		s.client.endpoint()+"/start_job",
		"application/json",
		bytes.NewBuffer(payload),
	)
	if err != nil {
		return fmt.Errorf("failed to send start job request: %w", err)
	}

	if result.StatusCode < 200 || result.StatusCode >= 300 {
		return fmt.Errorf(
			"start job failed: HTTP %d: %s",
			result.StatusCode,
			string(result.Body),
		)
	}

	return nil
}
