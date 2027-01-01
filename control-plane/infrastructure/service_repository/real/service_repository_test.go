package service_repository

import (
	"fmt"
	"sync"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
)

func TestNewServiceRepository(t *testing.T) {
	repository := NewServiceRepository()

	if repository == nil {
		t.Fatal("expected repository, got nil")
	}

	if repository.storage == nil {
		t.Fatal("expected initialized storage map")
	}

	if len(repository.storage) != 0 {
		t.Fatalf("expected empty storage, got %d services", len(repository.storage))
	}
}

func TestServiceRepository_Create(t *testing.T) {
	repository := NewServiceRepository()

	newService := service.Service{
		ID:   "service-1",
		Name: "test-service",
	}

	if err := repository.Create(newService); err != nil {
		t.Fatalf("expected no error, got: %v", err)
	}

	storedService, err := repository.Get("service-1")
	if err != nil {
		t.Fatalf("expected service to exist: %v", err)
	}

	if storedService != newService {
		t.Errorf("expected %+v, got %+v", newService, storedService)
	}

	updatedService := service.Service{
		ID:   "service-1",
		Name: "updated-service",
	}

	if err := repository.Create(updatedService); err != nil {
		t.Fatalf("expected no error when overwriting service: %v", err)
	}

	storedService, err = repository.Get("service-1")
	if err != nil {
		t.Fatalf("failed to retrieve updated service: %v", err)
	}

	if storedService != updatedService {
		t.Errorf("expected %+v, got %+v", updatedService, storedService)
	}

	allServices, err := repository.GetAll()
	if err != nil {
		t.Fatalf("failed to retrieve services: %v", err)
	}

	if len(allServices) != 1 {
		t.Errorf("expected 1 service after overwrite, got %d", len(allServices))
	}
}

func TestServiceRepository_Get(t *testing.T) {
	repository := NewServiceRepository()

	newService := service.Service{
		ID:   "service-1",
		Name: "test-service",
	}

	if err := repository.Create(newService); err != nil {
		t.Fatalf("failed to create service: %v", err)
	}

	t.Run("service exists", func(t *testing.T) {
		result, err := repository.Get("service-1")

		if err != nil {
			t.Fatalf("expected no error, got: %v", err)
		}

		if result != newService {
			t.Errorf("expected %+v, got %+v", newService, result)
		}
	})

	t.Run("service does not exist", func(t *testing.T) {
		result, err := repository.Get("missing-service")

		if err == nil {
			t.Fatal("expected error when service does not exist")
		}

		if result != (service.Service{}) {
			t.Errorf("expected empty service, got %+v", result)
		}
	})
}

func TestServiceRepository_GetAll(t *testing.T) {
	t.Run("populated repository", func(t *testing.T) {
		repository := NewServiceRepository()

		expectedServices := []service.Service{
			{ID: "service-1", Name: "web-server"},
			{ID: "service-2", Name: "database"},
			{ID: "service-3", Name: "cache"},
		}

		for _, newService := range expectedServices {
			if err := repository.Create(newService); err != nil {
				t.Fatalf("failed to create service: %v", err)
			}
		}

		result, err := repository.GetAll()
		if err != nil {
			t.Fatalf("expected no error, got: %v", err)
		}

		if len(result) != len(expectedServices) {
			t.Fatalf("expected %d services, got %d",
				len(expectedServices), len(result))
		}

		expected := make(map[string]service.Service)

		for _, newService := range expectedServices {
			expected[newService.ID] = newService
		}

		for _, actual := range result {
			expectedService, exists := expected[actual.ID]

			if !exists {
				t.Errorf("unexpected service ID: %s", actual.ID)
				continue
			}

			if actual != expectedService {
				t.Errorf("expected %+v, got %+v", expectedService, actual)
			}
		}
	})

	t.Run("empty repository", func(t *testing.T) {
		repository := NewServiceRepository()

		result, err := repository.GetAll()
		if err != nil {
			t.Fatalf("expected no error, got: %v", err)
		}

		if len(result) != 0 {
			t.Errorf("expected 0 services, got %d", len(result))
		}
	})
}

func TestServiceRepository_Delete(t *testing.T) {
	t.Run("service exists", func(t *testing.T) {
		repository := NewServiceRepository()

		newService := service.Service{
			ID:   "service-1",
			Name: "test-service",
		}

		if err := repository.Create(newService); err != nil {
			t.Fatalf("failed to create service: %v", err)
		}

		if err := repository.Delete("service-1"); err != nil {
			t.Fatalf("expected no error, got: %v", err)
		}

		_, err := repository.Get("service-1")
		if err == nil {
			t.Fatal("expected error when retrieving deleted service")
		}

		result, err := repository.GetAll()
		if err != nil {
			t.Fatalf("failed to retrieve services: %v", err)
		}

		if len(result) != 0 {
			t.Errorf("expected empty repository, got %d services", len(result))
		}
	})

	t.Run("service does not exist", func(t *testing.T) {
		repository := NewServiceRepository()

		err := repository.Delete("missing-service")

		if err == nil {
			t.Fatal("expected error when deleting nonexistent service")
		}
	})
}

func TestServiceRepository_UpdateWithDataPlane(t *testing.T) {
	t.Run("deletes services missing from Data Plane", func(t *testing.T) {
		repository := NewServiceRepository()

		controlPlaneServices := []service.Service{
			{ID: "service-1", Name: "web"},
			{ID: "service-2", Name: "database"},
			{ID: "service-3", Name: "cache"},
		}

		for _, newService := range controlPlaneServices {
			if err := repository.Create(newService); err != nil {
				t.Fatalf("failed to create service: %v", err)
			}
		}

		dataPlaneServices := []service.Service{
			{ID: "service-1"},
			{ID: "service-3"},
		}

		result, err := repository.UpdateWithDataPlane(dataPlaneServices)
		if err != nil {
			t.Fatalf("expected no error, got: %v", err)
		}

		if len(result) != 2 {
			t.Fatalf("expected 2 services, got %d", len(result))
		}

		if _, err := repository.Get("service-1"); err != nil {
			t.Error("expected service-1 to remain in repository")
		}

		if _, err := repository.Get("service-3"); err != nil {
			t.Error("expected service-3 to remain in repository")
		}

		if _, err := repository.Get("service-2"); err == nil {
			t.Error("expected service-2 to be deleted")
		}
	})

	t.Run("no services need deletion", func(t *testing.T) {
		repository := NewServiceRepository()

		services := []service.Service{
			{ID: "service-1"},
			{ID: "service-2"},
		}

		for _, newService := range services {
			if err := repository.Create(newService); err != nil {
				t.Fatalf("failed to create service: %v", err)
			}
		}

		result, err := repository.UpdateWithDataPlane(services)
		if err != nil {
			t.Fatalf("expected no error, got: %v", err)
		}

		if len(result) != len(services) {
			t.Errorf("expected %d services, got %d", len(services), len(result))
		}
	})

	t.Run("empty Data Plane deletes all services", func(t *testing.T) {
		repository := NewServiceRepository()

		services := []service.Service{
			{ID: "service-1"},
			{ID: "service-2"},
		}

		for _, newService := range services {
			if err := repository.Create(newService); err != nil {
				t.Fatalf("failed to create service: %v", err)
			}
		}

		result, err := repository.UpdateWithDataPlane([]service.Service{})
		if err != nil {
			t.Fatalf("expected no error, got: %v", err)
		}

		if len(result) != 0 {
			t.Errorf("expected empty result, got %d services", len(result))
		}
	})

	t.Run("empty repository remains empty", func(t *testing.T) {
		repository := NewServiceRepository()

		dataPlaneServices := []service.Service{
			{ID: "service-1"},
		}

		result, err := repository.UpdateWithDataPlane(dataPlaneServices)
		if err != nil {
			t.Fatalf("expected no error, got: %v", err)
		}

		if len(result) != 0 {
			t.Errorf("expected empty result, got %d services", len(result))
		}
	})
}

func TestServiceRepository_DeleteAll(t *testing.T) {
	repository := NewServiceRepository()

	services := []service.Service{
		{ID: "service-1", Name: "web"},
		{ID: "service-2", Name: "database"},
		{ID: "service-3", Name: "cache"},
	}

	for _, newService := range services {
		if err := repository.Create(newService); err != nil {
			t.Fatalf("failed to create service: %v", err)
		}
	}

	if err := repository.DeleteAll(); err != nil {
		t.Fatalf("expected DeleteAll to succeed, got: %v", err)
	}

	result, err := repository.GetAll()
	if err != nil {
		t.Fatalf("failed to retrieve services: %v", err)
	}

	if len(result) != 0 {
		t.Errorf("expected empty repository, got %d services", len(result))
	}

	// DeleteAll should also succeed when the repository is already empty.
	if err := repository.DeleteAll(); err != nil {
		t.Fatalf("expected DeleteAll to succeed on empty repository, got: %v", err)
	}

	// Verify the repository remains usable after clearing.
	newService := service.Service{
		ID:   "service-4",
		Name: "new-service",
	}

	if err := repository.Create(newService); err != nil {
		t.Fatalf("failed to create service after DeleteAll: %v", err)
	}

	storedService, err := repository.Get("service-4")
	if err != nil {
		t.Fatalf("failed to retrieve service after DeleteAll: %v", err)
	}

	if storedService != newService {
		t.Errorf("expected %+v, got %+v", newService, storedService)
	}
}

func TestServiceRepository_ConcurrentOperations(t *testing.T) {
	repository := NewServiceRepository()

	const serviceCount = 100
	const readerCount = 10
	const updaterCount = 5

	var wg sync.WaitGroup

	// Phase 1: Concurrently create unique services.
	for i := 0; i < serviceCount; i++ {
		wg.Add(1)

		go func(id int) {
			defer wg.Done()

			newService := service.Service{
				ID:   fmt.Sprintf("service-%d", id),
				Name: fmt.Sprintf("test-service-%d", id),
			}

			if err := repository.Create(newService); err != nil {
				t.Errorf("failed to create service: %v", err)
			}
		}(i)
	}

	wg.Wait()

	allServices, err := repository.GetAll()
	if err != nil {
		t.Fatalf("failed to retrieve services: %v", err)
	}

	if len(allServices) != serviceCount {
		t.Fatalf("expected %d services, got %d", serviceCount, len(allServices))
	}

	// Phase 2: Concurrent reads and reconciliation.
	dataPlaneSnapshot := make([]service.Service, serviceCount)

	for i := 0; i < serviceCount; i++ {
		dataPlaneSnapshot[i] = service.Service{
			ID: fmt.Sprintf("service-%d", i),
		}
	}

	for i := 0; i < readerCount; i++ {
		wg.Add(1)

		go func() {
			defer wg.Done()

			for j := 0; j < 20; j++ {
				services, err := repository.GetAll()
				if err != nil {
					t.Errorf("GetAll failed: %v", err)
					return
				}

				if len(services) != serviceCount {
					t.Errorf("expected %d services, got %d",
						serviceCount, len(services))
					return
				}

				if _, err := repository.Get("service-1"); err != nil {
					t.Errorf("Get failed: %v", err)
					return
				}
			}
		}()
	}

	for i := 0; i < updaterCount; i++ {
		wg.Add(1)

		go func() {
			defer wg.Done()

			result, err := repository.UpdateWithDataPlane(dataPlaneSnapshot)
			if err != nil {
				t.Errorf("UpdateWithDataPlane failed: %v", err)
				return
			}

			if len(result) != serviceCount {
				t.Errorf("expected %d services after reconciliation, got %d",
					serviceCount, len(result))
			}
		}()
	}

	wg.Wait()

	allServices, err = repository.GetAll()
	if err != nil {
		t.Fatalf("failed to retrieve services: %v", err)
	}

	if len(allServices) != serviceCount {
		t.Fatalf("expected %d services, got %d", serviceCount, len(allServices))
	}

	// Phase 3: Concurrently delete every service.
	for i := 0; i < serviceCount; i++ {
		wg.Add(1)

		go func(id int) {
			defer wg.Done()

			serviceID := fmt.Sprintf("service-%d", id)

			if err := repository.Delete(serviceID); err != nil {
				t.Errorf("failed to delete %s: %v", serviceID, err)
			}
		}(i)
	}

	wg.Wait()

	allServices, err = repository.GetAll()
	if err != nil {
		t.Fatalf("failed to retrieve final repository state: %v", err)
	}

	if len(allServices) != 0 {
		t.Errorf("expected empty repository after deletion, got %d services",
			len(allServices))
	}
}
