package service_repository

import (
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/mock_method"
)

type MockServiceRepository struct {
	CreateMethod mock_method.MockMethod[service.Service, struct{}]

	GetMethod mock_method.MockMethod[string, service.Service]

	GetAllMethod mock_method.MockMethod[struct{}, []service.Service]

	DeleteMethod mock_method.MockMethod[string, struct{}]

	DeleteAllMethod mock_method.MockMethod[struct{}, struct{}]

	UpdateMethod mock_method.MockMethod[[]service.Service, []service.Service]
}

func (m *MockServiceRepository) Create(s service.Service) error {
	_, err := m.CreateMethod.Execute(s)
	return err
}

func (m *MockServiceRepository) Get(id string) (service.Service, error) {
	return m.GetMethod.Execute(id)
}

func (m *MockServiceRepository) GetAll() ([]service.Service, error) {
	return m.GetAllMethod.Execute(struct{}{})
}

func (m *MockServiceRepository) Delete(id string) error {
	_, err := m.DeleteMethod.Execute(id)
	return err
}

func (m *MockServiceRepository) DeleteAll() error {
	_, err := m.DeleteAllMethod.Execute(struct{}{})
	return err
}

func (m *MockServiceRepository) UpdateWithDataPlane(jobs []service.Service) ([]service.Service, error) {
	return m.UpdateMethod.Execute(jobs)
}
