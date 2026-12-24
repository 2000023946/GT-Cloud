package disk_manager

import (
	"bytes"
	"errors"
	"io"
	"os"
	"reflect"
	"strings"
	"testing"
)

func TestMockDiskManager_ReadAll(t *testing.T) {
	expected := []byte("hello world")
	mock := &MockDiskManager{}

	result, err := mock.ReadAll(bytes.NewReader(expected))

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !bytes.Equal(result, expected) {
		t.Fatalf("expected %q, got %q", expected, result)
	}

	if !mock.ReadMethod.Called {
		t.Fatal("expected ReadMethod to be called")
	}

	if mock.ReadMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.ReadMethod.CallCount)
	}
}

func TestMockDiskManager_ReadAllReturnValue(t *testing.T) {
	expected := []byte("mocked data")
	mock := &MockDiskManager{}
	mock.ReadMethod.ReturnValue = expected

	result, err := mock.ReadAll(strings.NewReader("actual data"))

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !bytes.Equal(result, expected) {
		t.Fatalf("expected %q, got %q", expected, result)
	}
}

func TestMockDiskManager_ReadAllError(t *testing.T) {
	expectedErr := errors.New("read failed")
	mock := &MockDiskManager{}
	mock.ReadMethod.Err = expectedErr

	result, err := mock.ReadAll(strings.NewReader("data"))

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if result != nil {
		t.Fatalf("expected nil result, got %q", result)
	}

	if !mock.ReadMethod.Called {
		t.Fatal("expected ReadMethod to be called")
	}
}

func TestMockDiskManager_ReadAllCallback(t *testing.T) {
	expected := []byte("callback data")
	mock := &MockDiskManager{}

	mock.ReadMethod.Callback = func(r io.Reader) ([]byte, error) {
		return io.ReadAll(r)
	}

	result, err := mock.ReadAll(strings.NewReader("callback data"))

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !bytes.Equal(result, expected) {
		t.Fatalf("expected %q, got %q", expected, result)
	}
}

func TestMockDiskManager_WriteFile(t *testing.T) {
	mock := &MockDiskManager{}

	name := "test.txt"
	data := []byte("hello")
	perm := os.FileMode(0644)

	err := mock.WriteFile(name, data, perm)

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !mock.WriteMethod.Called {
		t.Fatal("expected WriteMethod to be called")
	}

	if mock.WriteMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.WriteMethod.CallCount)
	}

	input := mock.WriteMethod.Inputs[0]

	if input.Name != name {
		t.Fatalf("expected name %s, got %s", name, input.Name)
	}

	if !reflect.DeepEqual(input.Data, data) {
		t.Fatalf("expected data %q, got %q", data, input.Data)
	}

	if input.Perm != perm {
		t.Fatalf("expected permission %v, got %v", perm, input.Perm)
	}
}

func TestMockDiskManager_WriteFileError(t *testing.T) {
	expectedErr := errors.New("write failed")
	mock := &MockDiskManager{}
	mock.WriteMethod.Err = expectedErr

	err := mock.WriteFile("test.txt", []byte("data"), 0644)

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if !mock.WriteMethod.Called {
		t.Fatal("expected WriteMethod to be called")
	}
}

func TestMockDiskManager_WriteFileCallback(t *testing.T) {
	mock := &MockDiskManager{}
	expectedErr := errors.New("callback failed")

	mock.WriteMethod.Callback = func(input WriteFileInput) (struct{}, error) {
		if input.Name != "test.txt" {
			t.Errorf("expected name test.txt, got %s", input.Name)
		}

		if string(input.Data) != "hello" {
			t.Errorf("expected data hello, got %s", input.Data)
		}

		if input.Perm != 0644 {
			t.Errorf("expected permission 0644, got %v", input.Perm)
		}

		return struct{}{}, expectedErr
	}

	err := mock.WriteFile("test.txt", []byte("hello"), 0644)

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}
