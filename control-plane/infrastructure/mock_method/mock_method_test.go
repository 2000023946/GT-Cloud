package mock_method

import (
	"errors"
	"testing"
)

func TestMockMethod_ExecuteDefaultValues(t *testing.T) {
	mock := &MockMethod[string, int]{}

	result, err := mock.Execute("test")

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if result != 0 {
		t.Fatalf("expected zero value, got %d", result)
	}

	if !mock.Called {
		t.Fatal("expected Called to be true")
	}

	if mock.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.CallCount)
	}

	if len(mock.Inputs) != 1 || mock.Inputs[0] != "test" {
		t.Fatalf("expected input [test], got %v", mock.Inputs)
	}
}

func TestMockMethod_ExecuteReturnValue(t *testing.T) {
	mock := &MockMethod[string, int]{
		ReturnValue: 42,
	}

	result, err := mock.Execute("test")

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if result != 42 {
		t.Fatalf("expected 42, got %d", result)
	}
}

func TestMockMethod_ExecuteError(t *testing.T) {
	expectedErr := errors.New("mock error")

	mock := &MockMethod[string, int]{
		Err:         expectedErr,
		ReturnValue: 42,
	}

	result, err := mock.Execute("test")

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if result != 42 {
		t.Fatalf("expected return value 42, got %d", result)
	}
}

func TestMockMethod_ExecuteCallback(t *testing.T) {
	mock := &MockMethod[string, int]{
		Callback: func(input string) (int, error) {
			return len(input), nil
		},
	}

	result, err := mock.Execute("hello")

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if result != 5 {
		t.Fatalf("expected 5, got %d", result)
	}
}

func TestMockMethod_ExecuteCallbackError(t *testing.T) {
	expectedErr := errors.New("callback failed")

	mock := &MockMethod[string, int]{
		Callback: func(input string) (int, error) {
			return 0, expectedErr
		},
	}

	_, err := mock.Execute("test")

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockMethod_ExecuteCallbackOverridesConfiguredValues(t *testing.T) {
	mock := &MockMethod[string, int]{
		ReturnValue: 10,
		Err:         errors.New("configured error"),
		Callback: func(input string) (int, error) {
			return 20, nil
		},
	}

	result, err := mock.Execute("test")

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if result != 20 {
		t.Fatalf("expected callback result 20, got %d", result)
	}
}

func TestMockMethod_ExecuteMultipleCalls(t *testing.T) {
	mock := &MockMethod[string, int]{
		ReturnValue: 100,
	}

	inputs := []string{"first", "second", "third"}

	for _, input := range inputs {
		_, err := mock.Execute(input)
		if err != nil {
			t.Fatalf("unexpected error: %v", err)
		}
	}

	if !mock.Called {
		t.Fatal("expected Called to be true")
	}

	if mock.CallCount != len(inputs) {
		t.Fatalf("expected %d calls, got %d", len(inputs), mock.CallCount)
	}

	if len(mock.Inputs) != len(inputs) {
		t.Fatalf("expected %d recorded inputs, got %d", len(inputs), len(mock.Inputs))
	}

	for i, input := range inputs {
		if mock.Inputs[i] != input {
			t.Errorf("input %d: expected %q, got %q", i, input, mock.Inputs[i])
		}
	}
}
