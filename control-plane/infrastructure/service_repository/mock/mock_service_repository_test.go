package service_repository

import (
	"errors"
	"reflect"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
)

func TestMockServiceRepository_Create(t *testing.T) {
	expected := service.Service{}
	mock := &MockServiceRepository{}

	err := mock.Create(expected)

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !mock.CreateMethod.Called {
		t.Fatal("expected CreateMethod to be called")
	}

	if mock.CreateMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.CreateMethod.CallCount)
	}

	if len(mock.CreateMethod.Inputs) != 1 {
		t.Fatalf("expected 1 input, got %d", len(mock.CreateMethod.Inputs))
	}

	if !reflect.DeepEqual(mock.CreateMethod.Inputs[0], expected) {
		t.Fatal("unexpected service passed to Create")
	}
}

func TestMockServiceRepository_CreateError(t *testing.T) {
	expectedErr := errors.New("create failed")

	mock := &MockServiceRepository{}
	mock.CreateMethod.Err = expectedErr

	err := mock.Create(service.Service{})

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockServiceRepository_Get(t *testing.T) {
	expected := service.Service{}

	mock := &MockServiceRepository{}
	mock.GetMethod.ReturnValue = expected

	result, err := mock.Get("service-123")

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !reflect.DeepEqual(result, expected) {
		t.Fatalf("expected service %+v, got %+v", expected, result)
	}

	if !mock.GetMethod.Called {
		t.Fatal("expected GetMethod to be called")
	}

	if mock.GetMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.GetMethod.CallCount)
	}

	if len(mock.GetMethod.Inputs) != 1 {
		t.Fatalf("expected 1 input, got %d", len(mock.GetMethod.Inputs))
	}

	if mock.GetMethod.Inputs[0] != "service-123" {
		t.Fatalf("expected ID service-123, got %s", mock.GetMethod.Inputs[0])
	}
}

func TestMockServiceRepository_GetError(t *testing.T) {
	expectedErr := errors.New("get failed")

	mock := &MockServiceRepository{}
	mock.GetMethod.Err = expectedErr

	_, err := mock.Get("service-123")

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockServiceRepository_GetAll(t *testing.T) {
	expected := []service.Service{
		{},
		{},
	}

	mock := &MockServiceRepository{}
	mock.GetAllMethod.ReturnValue = expected

	result, err := mock.GetAll()

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !reflect.DeepEqual(result, expected) {
		t.Fatalf("expected %+v, got %+v", expected, result)
	}

	if !mock.GetAllMethod.Called {
		t.Fatal("expected GetAllMethod to be called")
	}

	if mock.GetAllMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.GetAllMethod.CallCount)
	}

	if len(mock.GetAllMethod.Inputs) != 1 {
		t.Fatalf("expected 1 input, got %d", len(mock.GetAllMethod.Inputs))
	}
}

func TestMockServiceRepository_GetAllError(t *testing.T) {
	expectedErr := errors.New("get all failed")

	mock := &MockServiceRepository{}
	mock.GetAllMethod.Err = expectedErr

	_, err := mock.GetAll()

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockServiceRepository_Delete(t *testing.T) {
	mock := &MockServiceRepository{}

	err := mock.Delete("service-123")

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !mock.DeleteMethod.Called {
		t.Fatal("expected DeleteMethod to be called")
	}

	if mock.DeleteMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.DeleteMethod.CallCount)
	}

	if len(mock.DeleteMethod.Inputs) != 1 {
		t.Fatalf("expected 1 input, got %d", len(mock.DeleteMethod.Inputs))
	}

	if mock.DeleteMethod.Inputs[0] != "service-123" {
		t.Fatalf("expected ID service-123, got %s", mock.DeleteMethod.Inputs[0])
	}
}

func TestMockServiceRepository_DeleteError(t *testing.T) {
	expectedErr := errors.New("delete failed")

	mock := &MockServiceRepository{}
	mock.DeleteMethod.Err = expectedErr

	err := mock.Delete("service-123")

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockServiceRepository_DeleteAll(t *testing.T) {
	mock := &MockServiceRepository{}

	err := mock.DeleteAll()

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !mock.DeleteAllMethod.Called {
		t.Fatal("expected DeleteAllMethod to be called")
	}

	if mock.DeleteAllMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.DeleteAllMethod.CallCount)
	}

	if len(mock.DeleteAllMethod.Inputs) != 1 {
		t.Fatalf("expected 1 input, got %d", len(mock.DeleteAllMethod.Inputs))
	}
}

func TestMockServiceRepository_DeleteAllError(t *testing.T) {
	expectedErr := errors.New("delete all failed")

	mock := &MockServiceRepository{}
	mock.DeleteAllMethod.Err = expectedErr

	err := mock.DeleteAll()

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockServiceRepository_UpdateWithDataPlane(t *testing.T) {
	jobs := []service.Service{
		{},
		{},
	}

	expected := []service.Service{
		{},
	}

	mock := &MockServiceRepository{}
	mock.UpdateMethod.ReturnValue = expected

	result, err := mock.UpdateWithDataPlane(jobs)

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !reflect.DeepEqual(result, expected) {
		t.Fatalf("expected %+v, got %+v", expected, result)
	}

	if !mock.UpdateMethod.Called {
		t.Fatal("expected UpdateMethod to be called")
	}

	if mock.UpdateMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.UpdateMethod.CallCount)
	}

	if len(mock.UpdateMethod.Inputs) != 1 {
		t.Fatalf("expected 1 input, got %d", len(mock.UpdateMethod.Inputs))
	}

	if !reflect.DeepEqual(mock.UpdateMethod.Inputs[0], jobs) {
		t.Fatal("unexpected jobs passed to UpdateWithDataPlane")
	}
}

func TestMockServiceRepository_UpdateWithDataPlaneError(t *testing.T) {
	expectedErr := errors.New("update failed")

	mock := &MockServiceRepository{}
	mock.UpdateMethod.Err = expectedErr

	_, err := mock.UpdateWithDataPlane([]service.Service{})

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}
