package file

import (
	"errors"
	"mime/multipart"
	"testing"
)

func TestCreateMockCodeFile(t *testing.T) {
	mock := CreateMockCodeFile("main.go", 1024)

	if mock.Filename() != "main.go" {
		t.Fatalf("expected filename main.go, got %s", mock.FilenameMethod.ReturnValue)
	}

	if mock.Size() != 1024 {
		t.Fatalf("expected size 1024, got %d", mock.SizeMethod.ReturnValue)
	}
}

func TestMockCodeFile_Filename(t *testing.T) {
	mock := CreateMockCodeFile("main.go", 1024)

	filename := mock.Filename()

	if filename != "main.go" {
		t.Fatalf("expected filename main.go, got %s", filename)
	}

	if !mock.FilenameMethod.Called {
		t.Fatal("expected FilenameMethod to be called")
	}

	if mock.FilenameMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.FilenameMethod.CallCount)
	}
}

func TestMockCodeFile_Open(t *testing.T) {
	mock := &MockCodeFile{}

	expectedErr := errors.New("open failed")
	mock.OpenMethod.Err = expectedErr

	result, err := mock.Open()

	if result != nil {
		t.Fatalf("expected nil file, got %v", result)
	}

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if !mock.OpenMethod.Called {
		t.Fatal("expected OpenMethod to be called")
	}

	if mock.OpenMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.OpenMethod.CallCount)
	}
}

func TestMockCodeFile_OpenReturnValue(t *testing.T) {
	mock := &MockCodeFile{}

	var expectedFile multipart.File
	mock.OpenMethod.ReturnValue = expectedFile

	result, err := mock.Open()

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if result != expectedFile {
		t.Fatalf("expected file %v, got %v", expectedFile, result)
	}
}

func TestMockCodeFile_Size(t *testing.T) {
	mock := CreateMockCodeFile("main.go", 2048)

	size := mock.Size()

	if size != 2048 {
		t.Fatalf("expected size 2048, got %d", size)
	}

	if !mock.SizeMethod.Called {
		t.Fatal("expected SizeMethod to be called")
	}

	if mock.SizeMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.SizeMethod.CallCount)
	}
}

func TestMockCodeFile_Callbacks(t *testing.T) {
	mock := &MockCodeFile{}

	mock.FilenameMethod.Callback = func(_ struct{}) (string, error) {
		return "callback.go", nil
	}

	mock.SizeMethod.Callback = func(_ struct{}) (int, error) {
		return 512, nil
	}

	if filename := mock.Filename(); filename != "callback.go" {
		t.Fatalf("expected callback.go, got %s", filename)
	}

	if size := mock.Size(); size != 512 {
		t.Fatalf("expected size 512, got %d", size)
	}
}
