package json_adapter

import (
	"errors"
	"reflect"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/resource"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/service"
)

func TestMockJsonAdapter_Marshal(t *testing.T) {
	expected := []byte(`{"name":"test"}`)
	content := "test content"

	mock := &MockJsonAdapter{}
	mock.MarshalMethod.ReturnValue = expected

	result, err := mock.Marshal(content)

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !reflect.DeepEqual(result, expected) {
		t.Fatalf("expected %s, got %s", expected, result)
	}

	if !mock.MarshalMethod.Called {
		t.Fatal("expected MarshalMethod to be called")
	}

	if mock.MarshalMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.MarshalMethod.CallCount)
	}

	if mock.MarshalMethod.Inputs[0] != content {
		t.Fatalf("expected input %v, got %v", content, mock.MarshalMethod.Inputs[0])
	}
}

func TestMockJsonAdapter_MarshalError(t *testing.T) {
	expectedErr := errors.New("marshal failed")

	mock := &MockJsonAdapter{}
	mock.MarshalMethod.Err = expectedErr

	_, err := mock.Marshal("test")

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if !mock.MarshalMethod.Called {
		t.Fatal("expected MarshalMethod to be called")
	}
}

func TestMockJsonAdapter_UnmarshalResource(t *testing.T) {
	expected := resource.Resource{
		CPU:    2.5,
		Memory: 512,
	}

	data := []byte(`{"CPU":2.5,"Memory":512}`)

	mock := &MockJsonAdapter{}

	var result resource.Resource

	err := mock.Unmarshal(data, &result)

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !reflect.DeepEqual(result, expected) {
		t.Fatalf("expected resource %+v, got %+v", expected, result)
	}

	if !mock.UnmarshalMethod.Called {
		t.Fatal("expected UnmarshalMethod to be called")
	}

	if mock.UnmarshalMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.UnmarshalMethod.CallCount)
	}

	input := mock.UnmarshalMethod.Inputs[0]

	if !reflect.DeepEqual(input.Data, data) {
		t.Fatalf("expected data %v, got %v", data, input.Data)
	}

	if input.Target != &result {
		t.Fatal("expected target to be the result pointer")
	}
}

func TestMockJsonAdapter_UnmarshalServices(t *testing.T) {
	expected := []service.Service{
		{ID: "service-1"},
		{ID: "service-2"},
	}

	data := []byte(`[
		{"ID":"service-1"},
		{"ID":"service-2"}
	]`)

	mock := &MockJsonAdapter{}

	var result []service.Service

	err := mock.Unmarshal(data, &result)

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !reflect.DeepEqual(result, expected) {
		t.Fatalf("expected services %+v, got %+v", expected, result)
	}

	if !mock.UnmarshalMethod.Called {
		t.Fatal("expected UnmarshalMethod to be called")
	}
}

func TestMockJsonAdapter_UnmarshalError(t *testing.T) {
	expectedErr := errors.New("unmarshal failed")

	mock := &MockJsonAdapter{}
	mock.UnmarshalMethod.Err = expectedErr

	var result resource.Resource

	err := mock.Unmarshal([]byte(`{}`), &result)

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if !mock.UnmarshalMethod.Called {
		t.Fatal("expected UnmarshalMethod to be called")
	}
}

func TestMockJsonAdapter_UnmarshalInvalidJSON(t *testing.T) {
	mock := &MockJsonAdapter{}

	var result resource.Resource

	err := mock.Unmarshal([]byte(`invalid JSON`), &result)

	if err == nil {
		t.Fatal("expected JSON unmarshalling error")
	}

	if !mock.UnmarshalMethod.Called {
		t.Fatal("expected UnmarshalMethod to be called")
	}
}

func TestMockJsonAdapter_UnmarshalUnsupportedType(t *testing.T) {
	mock := &MockJsonAdapter{}

	var result string

	err := mock.Unmarshal([]byte(`"test"`), &result)

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !mock.UnmarshalMethod.Called {
		t.Fatal("expected UnmarshalMethod to be called")
	}

	if result != "test" {
		t.Fatalf("expected result %q, got %q", "test", result)
	}
}

func TestMockJsonAdapter_UnmarshalCallback(t *testing.T) {
	expectedErr := errors.New("custom unmarshal callback")

	mock := &MockJsonAdapter{}

	mock.UnmarshalMethod.Callback = func(input UnmarshalInput) (struct{}, error) {
		if string(input.Data) != `{"name":"test"}` {
			t.Errorf("unexpected data: %s", input.Data)
		}

		if input.Target == nil {
			t.Error("expected target to be provided")
		}

		return struct{}{}, expectedErr
	}

	var result resource.Resource

	err := mock.Unmarshal([]byte(`{"name":"test"}`), &result)

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}
