package bootstrap // Or place in a shared mocks package (e.g., package mocks)

import (
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/mock_method"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/repository"
)

type MockBootstrap struct {
	DataPlaneMock         mock_method.MockMethod[struct{}, application.IDataPlane]
	ServiceRepositoryMock mock_method.MockMethod[struct{}, repository.IServiceRepository]
	CodeRepositoryMock    mock_method.MockMethod[struct{}, repository.ICodeRepository]
}

// Compile-time check to verify MockBootstrap implements Bootstrap
var _ Bootstrap = (*MockBootstrap)(nil)

func (m *MockBootstrap) DataPlane() application.IDataPlane {
	res, _ := m.DataPlaneMock.Execute(struct{}{})
	return res
}

func (m *MockBootstrap) ServiceRepository() repository.IServiceRepository {
	res, _ := m.ServiceRepositoryMock.Execute(struct{}{})
	return res
}

func (m *MockBootstrap) CodeRepository() repository.ICodeRepository {
	res, _ := m.CodeRepositoryMock.Execute(struct{}{})
	return res
}
