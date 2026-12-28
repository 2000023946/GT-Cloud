package code_repository

import (
	"bytes"
	"errors"
	"mime/multipart"
	"os"
	"strings"
	"testing"

	disk_manager_mock "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/disk_manager/mock"
	file_mock "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/file/mock"
)

func TestCodeRepository_Save(t *testing.T) {
	t.Run("successful save", func(t *testing.T) {
		content := []byte("package main")

		diskManager := &disk_manager_mock.MockDiskManager{}
		repository := CodeRepository{
			diskManager: diskManager,
		}

		tempFile, err := os.CreateTemp(t.TempDir(), "main.go")
		if err != nil {
			t.Fatal(err)
		}
		defer tempFile.Close()

		if _, err := tempFile.Write(content); err != nil {
			t.Fatal(err)
		}

		codeFile := file_mock.CreateMockCodeFile("main.go", len(content))
		codeFile.OpenMethod.Callback = func(_ struct{}) (multipart.File, error) {
			return os.Open(tempFile.Name())
		}

		path, err := repository.Save(&codeFile)

		if err != nil {
			t.Fatalf("expected no error, got: %v", err)
		}

		if !strings.HasPrefix(path, "job/") {
			t.Errorf("expected path to start with job/, got %s", path)
		}

		if !strings.HasSuffix(path, "/main.go") {
			t.Errorf("expected path to end with /main.go, got %s", path)
		}

		if len(diskManager.WriteMethod.Inputs) == 0 {
			t.Fatal("expected WriteFile to be called")
		}

		writeInput := diskManager.WriteMethod.Inputs[0]

		if writeInput.Name != path {
			t.Errorf("expected written path %s, got %s", path, writeInput.Name)
		}

		if !bytes.Equal(writeInput.Data, content) {
			t.Errorf("expected written content %s, got %s", content, writeInput.Data)
		}

		if writeInput.Perm != 0644 {
			t.Errorf("expected permission 0644, got %v", writeInput.Perm)
		}
	})

	t.Run("file open error", func(t *testing.T) {
		expectedErr := errors.New("failed to open file")

		diskManager := &disk_manager_mock.MockDiskManager{}
		repository := CodeRepository{
			diskManager: diskManager,
		}

		codeFile := file_mock.CreateMockCodeFile("main.go", 10)
		codeFile.OpenMethod.Err = expectedErr

		path, err := repository.Save(&codeFile)

		if !errors.Is(err, expectedErr) {
			t.Errorf("expected error %v, got %v", expectedErr, err)
		}

		if path != "" {
			t.Errorf("expected empty path, got %s", path)
		}
	})

	t.Run("read file error", func(t *testing.T) {
		expectedErr := errors.New("failed to read file")

		diskManager := &disk_manager_mock.MockDiskManager{}
		diskManager.ReadMethod.Err = expectedErr

		repository := CodeRepository{
			diskManager: diskManager,
		}

		tempFile, err := os.CreateTemp(t.TempDir(), "main.go")
		if err != nil {
			t.Fatal(err)
		}
		defer tempFile.Close()

		codeFile := file_mock.CreateMockCodeFile("main.go", 10)
		codeFile.OpenMethod.Callback = func(_ struct{}) (multipart.File, error) {
			return os.Open(tempFile.Name())
		}

		path, err := repository.Save(&codeFile)

		if !errors.Is(err, expectedErr) {
			t.Errorf("expected error %v, got %v", expectedErr, err)
		}

		if path != "" {
			t.Errorf("expected empty path, got %s", path)
		}
	})

	t.Run("write file error", func(t *testing.T) {
		expectedErr := errors.New("failed to write file")

		diskManager := &disk_manager_mock.MockDiskManager{}
		diskManager.WriteMethod.Err = expectedErr

		repository := CodeRepository{
			diskManager: diskManager,
		}

		tempFile, err := os.CreateTemp(t.TempDir(), "main.go")
		if err != nil {
			t.Fatal(err)
		}
		defer tempFile.Close()

		codeFile := file_mock.CreateMockCodeFile("main.go", 10)
		codeFile.OpenMethod.Callback = func(_ struct{}) (multipart.File, error) {
			return os.Open(tempFile.Name())
		}

		path, err := repository.Save(&codeFile)

		if !errors.Is(err, expectedErr) {
			t.Errorf("expected error %v, got %v", expectedErr, err)
		}

		if path != "" {
			t.Errorf("expected empty path, got %s", path)
		}
	})
}
