package service_repository

import (
	"errors"
	"fmt"
	"maps"
	"slices"
	"sync"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
)

type ServiceRepository struct {
	mu      sync.Mutex
	storage map[string]service.Service
}

func NewServiceRepository() *ServiceRepository {
	return &ServiceRepository{
		storage: make(map[string]service.Service),
	}
}

func (s *ServiceRepository) Create(service service.Service) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	s.storage[service.ID] = service
	return nil
}

func (s *ServiceRepository) Get(job_id string) (service.Service, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	job, ok := s.storage[job_id]
	if !ok {
		return service.Service{}, fmt.Errorf("job %q not found in repository", job_id) // or a sentinel error like ErrNotFound
	}
	return job, nil
}

func (s *ServiceRepository) GetAll() ([]service.Service, error) {
	s.mu.Lock()
	defer s.mu.Unlock()
	return slices.Collect(maps.Values(s.storage)), nil
}

func (s *ServiceRepository) Delete(job_id string) error {
	s.mu.Lock()
	defer s.mu.Unlock()
	if _, exists := s.storage[job_id]; !exists {
		return fmt.Errorf("job %s not found", job_id)
	}

	delete(s.storage, job_id)
	return nil
}

func (s *ServiceRepository) UpdateWithDataPlane(data_plane_jobs []service.Service) ([]service.Service, error) {
	control_plane_jobs, err := s.GetAll()
	if err != nil {
		return nil, errors.New("Cannot fetch control plane jobs!")
	}
	// iterate thru the data -plane jobs
	// assume that control plane will have >= than data plane jobs
	// we iterate thru the storage and check if it is in the data plane
	// if not we deete from the control plane

	data_plane_set := make(map[string]struct{})
	for _, job := range data_plane_jobs {
		data_plane_set[job.ID] = struct{}{}
	}
	s.mu.Lock()
	for _, job := range control_plane_jobs {
		if _, exists := data_plane_set[job.ID]; !exists {
			delete(s.storage, job.ID)
		}
	}
	s.mu.Unlock()
	return s.GetAll()
}

func (s *ServiceRepository) DeleteAll() error {
	s.mu.Lock()
	defer s.mu.Unlock()

	clear(s.storage)
	return nil
}
