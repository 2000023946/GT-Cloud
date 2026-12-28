package bootstrap

import (
	"testing"

	code_repository "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/code_repository/mock"
	data_plane "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/data_plane/mock"
	service_repository "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/service_repository/mock"
)

func TestMockBootstrap_DataPlane(t *testing.T) {
	m := &MockBootstrap{}
	expected := &data_plane.MockDataPlane{}
	m.DataPlaneMock.ReturnValue = expected

	got := m.DataPlane()

	if !m.DataPlaneMock.Called || m.DataPlaneMock.CallCount != 1 {
		t.Fatalf("expected DataPlaneMock called once, got count=%d", m.DataPlaneMock.CallCount)
	}
	if len(m.DataPlaneMock.Inputs) != 1 || m.DataPlaneMock.Inputs[0] != (struct{}{}) {
		t.Errorf("expected empty struct input, got %+v", m.DataPlaneMock.Inputs)
	}
	if got != expected {
		t.Errorf("expected %v, got %v", expected, got)
	}
}

func TestMockBootstrap_ServiceRepository(t *testing.T) {
	m := &MockBootstrap{}
	expected := &service_repository.MockServiceRepository{}
	m.ServiceRepositoryMock.ReturnValue = expected

	got := m.ServiceRepository()

	if !m.ServiceRepositoryMock.Called || m.ServiceRepositoryMock.CallCount != 1 {
		t.Fatalf("expected ServiceRepositoryMock called once, got count=%d", m.ServiceRepositoryMock.CallCount)
	}
	if len(m.ServiceRepositoryMock.Inputs) != 1 || m.ServiceRepositoryMock.Inputs[0] != (struct{}{}) {
		t.Errorf("expected empty struct input, got %+v", m.ServiceRepositoryMock.Inputs)
	}
	if got != expected {
		t.Errorf("expected %v, got %v", expected, got)
	}
}

func TestMockBootstrap_CodeRepository(t *testing.T) {
	m := &MockBootstrap{}
	expected := &code_repository.MockCodeRepository{}
	m.CodeRepositoryMock.ReturnValue = expected

	got := m.CodeRepository()

	if !m.CodeRepositoryMock.Called || m.CodeRepositoryMock.CallCount != 1 {
		t.Fatalf("expected CodeRepositoryMock called once, got count=%d", m.CodeRepositoryMock.CallCount)
	}
	if len(m.CodeRepositoryMock.Inputs) != 1 || m.CodeRepositoryMock.Inputs[0] != (struct{}{}) {
		t.Errorf("expected empty struct input, got %+v", m.CodeRepositoryMock.Inputs)
	}
	if got != expected {
		t.Errorf("expected %v, got %v", expected, got)
	}
}
