package code_repository

import (
	"errors"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

func TestMockCodeRepository_Save(t *testing.T) {
	mock := &MockCodeRepository{}
	mock.SaveMethod.ReturnValue = "job/test-id/main.go"

	var codeFile application.IFile

	result, err := mock.Save(codeFile)

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if result != "job/test-id/main.go" {
		t.Fatalf("expected path job/test-id/main.go, got %s", result)
	}

	if !mock.SaveMethod.Called {
		t.Fatal("expected SaveMethod to be called")
	}

	if mock.SaveMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.SaveMethod.CallCount)
	}

	if len(mock.SaveMethod.Inputs) != 1 {
		t.Fatalf("expected 1 input, got %d", len(mock.SaveMethod.Inputs))
	}

	if mock.SaveMethod.Inputs[0] != codeFile {
		t.Fatal("expected input code file to be recorded")
	}
}

func TestMockCodeRepository_SaveError(t *testing.T) {
	expectedErr := errors.New("save failed")
	mock := &MockCodeRepository{}
	mock.SaveMethod.Err = expectedErr

	var codeFile application.IFile

	result, err := mock.Save(codeFile)

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if result != "" {
		t.Fatalf("expected empty path, got %s", result)
	}

	if !mock.SaveMethod.Called {
		t.Fatal("expected SaveMethod to be called")
	}
}

func TestMockCodeRepository_SaveCallback(t *testing.T) {
	mock := &MockCodeRepository{}

	expectedPath := "job/custom-id/main.go"

	mock.SaveMethod.Callback = func(codeFile application.IFile) (string, error) {
		if codeFile != nil {
			t.Error("expected nil code file")
		}

		return expectedPath, nil
	}

	result, err := mock.Save(nil)

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if result != expectedPath {
		t.Fatalf("expected path %s, got %s", expectedPath, result)
	}
}

func TestMockCodeRepository_Delete(t *testing.T) {
	mock := &MockCodeRepository{}

	err := mock.Delete("job/test-id/main.go")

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

	if mock.DeleteMethod.Inputs[0] != "job/test-id/main.go" {
		t.Fatalf("unexpected deleted path: %s", mock.DeleteMethod.Inputs[0])
	}
}

func TestMockCodeRepository_DeleteError(t *testing.T) {
	expectedErr := errors.New("delete failed")
	mock := &MockCodeRepository{}
	mock.DeleteMethod.Err = expectedErr

	err := mock.Delete("job/test-id/main.go")

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if !mock.DeleteMethod.Called {
		t.Fatal("expected DeleteMethod to be called")
	}
}

func TestMockCodeRepository_DeleteCallback(t *testing.T) {
	mock := &MockCodeRepository{}
	expectedErr := errors.New("callback failed")

	mock.DeleteMethod.Callback = func(path string) (struct{}, error) {
		if path != "job/test-id/main.go" {
			t.Errorf("unexpected path: %s", path)
		}

		return struct{}{}, expectedErr
	}

	err := mock.Delete("job/test-id/main.go")

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockCodeRepository_DeleteAllCodeFiles(t *testing.T) {
	mock := &MockCodeRepository{}

	err := mock.DeleteAllCodeFiles()

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !mock.DeleteAllCodeFilesMethod.Called {
		t.Fatal("expected DeleteAllCodeFilesMethod to be called")
	}

	if mock.DeleteAllCodeFilesMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.DeleteAllCodeFilesMethod.CallCount)
	}

	if len(mock.DeleteAllCodeFilesMethod.Inputs) != 1 {
		t.Fatalf("expected 1 input, got %d", len(mock.DeleteAllCodeFilesMethod.Inputs))
	}
}

func TestMockCodeRepository_DeleteAllCodeFilesError(t *testing.T) {
	expectedErr := errors.New("delete all failed")

	mock := &MockCodeRepository{}
	mock.DeleteAllCodeFilesMethod.Err = expectedErr

	err := mock.DeleteAllCodeFiles()

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if !mock.DeleteAllCodeFilesMethod.Called {
		t.Fatal("expected DeleteAllCodeFilesMethod to be called")
	}
}

func TestMockCodeRepository_DeleteAllCodeFilesCallback(t *testing.T) {
	mock := &MockCodeRepository{}

	expectedErr := errors.New("callback failed")

	mock.DeleteAllCodeFilesMethod.Callback = func(_ struct{}) (struct{}, error) {
		return struct{}{}, expectedErr
	}

	err := mock.DeleteAllCodeFiles()

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}
