package data_plane

import (
	"bytes"
	"encoding/json"
	"errors"
	"fmt"
	"os"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/globals"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/job_logs"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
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

type GetAllJobsResponse struct {
	Jobs    []string `json:"jobs"`
	IsError bool     `json:"is_error"`
	Message string   `json:"message"`
	Error   any      `json:"error"`
}

type GetJobLogsResponse struct {
	IsError bool   `json:"is_error"`
	Message string `json:"message"`
	Stdout  string `json:"stdout"`
	Stderr  string `json:"stderr"`
	Error   any    `json:"error"`
}

type GetJobResourcesResponse struct {
	CPUUsage    float32 `json:"cpu_usage"`
	MemoryUsage float32 `json:"memory_usage"`
	IsError     bool    `json:"is_error"`
	Message     string  `json:"message"`
	Error       any     `json:"error"`
}

type DataPlane struct {
	jsonAdapter application.IJsonAdapter
	httpAdapter application.IHttpAdapter
	baseURL     string
}

func New(baseURL string, jsonAdapter application.IJsonAdapter, httpAdapter application.IHttpAdapter) *DataPlane {
	fmt.Println("[DataPlane.New] Creating data-plane adapter.")
	fmt.Println("[DataPlane.New] Base URL:", baseURL)

	return &DataPlane{
		baseURL:     baseURL,
		jsonAdapter: jsonAdapter,
		httpAdapter: httpAdapter,
	}
}

func (s *DataPlane) endpoint() string {
	if s.baseURL != "" {
		fmt.Println("[DataPlane.endpoint] Using configured base URL:", s.baseURL)
		return s.baseURL
	}

	fmt.Println("[DataPlane.endpoint] Using global data-plane URL:", globals.DataPlaneUrl)
	return globals.DataPlaneUrl
}

func (s *DataPlane) StartJob(service service.Service) error {
	fmt.Println("\n========== DATA PLANE: START JOB ==========")
	fmt.Printf("[StartJob] Service: %+v\n", service)

	fileBytes, err := os.ReadFile(service.App.CodePath)
	if err != nil {
		return fmt.Errorf("failed to read application file: %w", err)
	}

	file := make([]int, len(fileBytes))
	for i, b := range fileBytes {
		file[i] = int(b)
	}

	request := StartJobRequest{
		ID:          service.ID,
		Name:        service.Name,
		CPU:         service.Resources.CPU,
		Memory:      service.Resources.Memory,
		Path:        service.App.CodePath,
		File:        file,
		Command:     service.App.Command,
		Environment: make([][2]string, 0),
	}

	payload, err := json.Marshal(request)
	if err != nil {
		fmt.Println("[StartJob] JSON marshal failed:", err)
		return err
	}

	fmt.Println("[StartJob] JSON payload:", string(payload))

	url := s.endpoint() + "/start_job"
	fmt.Println("[StartJob] POST URL:", url)
	fmt.Println("[StartJob] Sending request to Rust...")

	result, err := s.httpAdapter.Post(
		url,
		"application/json",
		bytes.NewBuffer(payload),
	)
	if err != nil {
		fmt.Println("[StartJob] HTTP POST failed:", err)
		return err
	}

	fmt.Println("[StartJob] Rust response received.")
	fmt.Println("[StartJob] Response status:", result.StatusCode)
	fmt.Println("[StartJob] Response body:", string(result.Body))

	if result.StatusCode < 200 || result.StatusCode >= 300 {
		return fmt.Errorf(
			"data plane StartJob request failed: HTTP %d: %s",
			result.StatusCode,
			string(result.Body),
		)
	}

	fmt.Println("[StartJob] Completed successfully.")
	return nil
}

func (s *DataPlane) GetJobLogs(jobId string) (job_logs.JobLogs, error) {
	fmt.Println("\n========== DATA PLANE: GET JOB LOGS ==========")
	fmt.Println("[GetJobLogs] Job ID:", jobId)

	url := s.endpoint() + "/job_logs/" + jobId
	fmt.Println("[GetJobLogs] GET URL:", url)
	fmt.Println("[GetJobLogs] Sending request to Rust...")

	result, err := s.httpAdapter.Get(url)
	if err != nil {
		fmt.Println("[GetJobLogs] HTTP GET failed:", err)
		return job_logs.JobLogs{}, errors.New("Error fetching the job logs!")
	}

	fmt.Println("[GetJobLogs] Rust response received.")
	fmt.Println("[GetJobLogs] Response status:", result.StatusCode)
	fmt.Println("[GetJobLogs] Response body:", string(result.Body))

	var response GetJobLogsResponse
	err = s.jsonAdapter.Unmarshal(result.Body, &response)
	if err != nil {
		fmt.Println("[GetJobLogs] JSON unmarshal failed:", err)
		return job_logs.JobLogs{}, fmt.Errorf(
			"Error converting response bytes to Job Logs object: %w", err,
		)
	}

	fmt.Println("[GetJobLogs] IsError:", response.IsError)
	fmt.Println("[GetJobLogs] Message:", response.Message)

	if response.IsError {
		fmt.Println("[GetJobLogs] Rust reported an application error.")
		return job_logs.JobLogs{}, errors.New(response.Message)
	}

	fmt.Println("[GetJobLogs] Stdout length:", len(response.Stdout))
	fmt.Println("[GetJobLogs] Stderr length:", len(response.Stderr))
	fmt.Println("[GetJobLogs] Completed successfully.")

	return job_logs.JobLogs{
		Stdout: response.Stdout,
		Stderr: response.Stderr,
	}, nil
}

func (s *DataPlane) GetJobResources(job_id string) (resource.Resource, error) {
	fmt.Println("\n========== DATA PLANE: GET JOB RESOURCES ==========")
	fmt.Println("[GetJobResources] Job ID:", job_id)

	url := s.endpoint() + "/job_resources/" + job_id
	fmt.Println("[GetJobResources] GET URL:", url)
	fmt.Println("[GetJobResources] Sending request to Rust...")

	result, err := s.httpAdapter.Get(url)
	if err != nil {
		fmt.Println("[GetJobResources] HTTP GET failed:", err)
		return resource.Resource{}, errors.New("Error fetching job resources!")
	}

	fmt.Println("[GetJobResources] Rust response received.")
	fmt.Println("[GetJobResources] Response status:", result.StatusCode)
	fmt.Println("[GetJobResources] Response body:", string(result.Body))

	var response GetJobResourcesResponse
	err = s.jsonAdapter.Unmarshal(result.Body, &response)
	if err != nil {
		fmt.Println("[GetJobResources] JSON unmarshal failed:", err)
		return resource.Resource{}, fmt.Errorf(
			"Error converting response bytes to Job Resources object: %w", err,
		)
	}

	fmt.Println("[GetJobResources] IsError:", response.IsError)
	fmt.Println("[GetJobResources] Message:", response.Message)

	if response.IsError {
		fmt.Println("[GetJobResources] Rust reported an application error.")
		return resource.Resource{}, errors.New(response.Message)
	}

	fmt.Println("[GetJobResources] CPU usage:", response.CPUUsage)
	fmt.Println("[GetJobResources] Memory usage:", response.MemoryUsage)
	fmt.Println("[GetJobResources] Completed successfully.")

	return resource.Resource{
		CPU:    response.CPUUsage,
		Memory: response.MemoryUsage,
	}, nil
}

func (s *DataPlane) DeleteJob(job_id string) error {
	fmt.Println("\n========== DATA PLANE: DELETE JOB ==========")
	fmt.Println("[DeleteJob] Job ID:", job_id)

	url := s.endpoint() + "/delete_job/" + job_id
	fmt.Println("[DeleteJob] DELETE URL:", url)
	fmt.Println("[DeleteJob] Sending request to Rust...")

	result, err := s.httpAdapter.Delete(url)
	if err != nil {
		fmt.Println("[DeleteJob] HTTP DELETE failed:", err)
		return errors.New("Error deleting the job!")
	}

	fmt.Println("[DeleteJob] Rust response received.")
	fmt.Println("[DeleteJob] Response status:", result.StatusCode)
	fmt.Println("[DeleteJob] Response body:", string(result.Body))

	if result.StatusCode < 200 || result.StatusCode >= 300 {
		return fmt.Errorf(
			"data plane DeleteJob request failed: HTTP %d: %s",
			result.StatusCode,
			string(result.Body),
		)
	}

	fmt.Println("[DeleteJob] Completed successfully.")
	return nil
}

func (s *DataPlane) GetAllJobs() ([]service.Service, error) {
	fmt.Println("\n========== DATA PLANE: GET ALL JOBS ==========")

	url := s.endpoint() + "/jobs"
	fmt.Println("[GetAllJobs] GET URL:", url)
	fmt.Println("[GetAllJobs] Sending request to Rust...")

	result, err := s.httpAdapter.Get(url)
	if err != nil {
		fmt.Println("[GetAllJobs] HTTP GET failed:", err)
		return nil, errors.New("Error getting all the jobs!")
	}

	fmt.Println("[GetAllJobs] Rust response received.")
	fmt.Println("[GetAllJobs] Response status:", result.StatusCode)
	fmt.Println("[GetAllJobs] Response body:", string(result.Body))

	var response GetAllJobsResponse
	err = s.jsonAdapter.Unmarshal(result.Body, &response)
	if err != nil {
		fmt.Println("[GetAllJobs] JSON unmarshal failed:", err)
		return nil, fmt.Errorf(
			"Error converting response bytes to Get All Jobs object: %w", err,
		)
	}

	fmt.Println("[GetAllJobs] IsError:", response.IsError)
	fmt.Println("[GetAllJobs] Message:", response.Message)
	fmt.Println("[GetAllJobs] Jobs returned:", response.Jobs)

	if response.IsError {
		fmt.Println("[GetAllJobs] Rust reported an application error.")
		return nil, errors.New(response.Message)
	}

	services := make([]service.Service, 0, len(response.Jobs))
	for _, jobID := range response.Jobs {
		fmt.Println("[GetAllJobs] Converting job ID:", jobID)

		services = append(services, service.Service{
			ID: jobID,
		})
	}

	fmt.Println("[GetAllJobs] Total jobs returned:", len(services))
	fmt.Println("[GetAllJobs] Completed successfully.")

	return services, nil
}
