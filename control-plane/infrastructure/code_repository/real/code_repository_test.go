package code_repository

import (
	"bytes"
	"errors"
	"mime/multipart"
	"os"
	"path/filepath"
	"strings"
	"testing"

	disk_manager_mock "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/disk_manager/mock"
	file "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/file/mock"
	file_mock "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/file/mock"
)

func createCodeFile(t *testing.T, filename string, content []byte) file.MockCodeFile {
	t.Helper()

	tempFile, err := os.CreateTemp(t.TempDir(), "main.go")
	if err != nil {
		t.Fatal(err)
	}

	if _, err := tempFile.Write(content); err != nil {
		tempFile.Close()
		t.Fatal(err)
	}

	if err := tempFile.Close(); err != nil {
		t.Fatal(err)
	}

	codeFile := file_mock.CreateMockCodeFile(filename, len(content))
	codeFile.OpenMethod.Callback = func(_ struct{}) (multipart.File, error) {
		return os.Open(tempFile.Name())
	}

	return codeFile
}

func TestCodeRepository_Save(t *testing.T) {
	t.Run("successful save", func(t *testing.T) {
		content := []byte("package main")

		diskManager := &disk_manager_mock.MockDiskManager{}
		repository := CodeRepository{
			diskManager: diskManager,
		}

		codeFile := createCodeFile(t, "main.go", content)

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

		if len(diskManager.WriteMethod.Inputs) != 1 {
			t.Fatalf("expected 1 WriteFile call, got %d", len(diskManager.WriteMethod.Inputs))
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

	t.Run("successful save with custom root", func(t *testing.T) {
		content := []byte("package main")
		root := "custom-storage"

		diskManager := &disk_manager_mock.MockDiskManager{}
		repository := CodeRepository{
			diskManager: diskManager,
			root:        root,
		}

		codeFile := createCodeFile(t, "main.go", content)

		path, err := repository.Save(&codeFile)

		if err != nil {
			t.Fatalf("expected no error, got %v", err)
		}

		if !strings.HasPrefix(path, root+"/") {
			t.Errorf("expected path to start with %s/, got %s", root, path)
		}
	})

	t.Run("nil code file", func(t *testing.T) {
		repository := CodeRepository{}

		path, err := repository.Save(nil)

		if err == nil {
			t.Fatal("expected error for nil code file")
		}

		if path != "" {
			t.Errorf("expected empty path, got %s", path)
		}
	})

	t.Run("invalid filenames", func(t *testing.T) {
		filenames := []string{
			"",
			".",
			"..",
			"../main.go",
			"folder/main.go",
			"folder\\main.go",
			"main:go",
		}

		for _, filename := range filenames {
			t.Run(filename, func(t *testing.T) {
				repository := CodeRepository{}
				codeFile := file_mock.CreateMockCodeFile(filename, 10)

				path, err := repository.Save(&codeFile)

				if err == nil {
					t.Fatal("expected filename validation error")
				}

				if path != "" {
					t.Errorf("expected empty path, got %s", path)
				}
			})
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

		codeFile := createCodeFile(t, "main.go", []byte("package main"))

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

		codeFile := createCodeFile(t, "main.go", []byte("package main"))

		path, err := repository.Save(&codeFile)

		if !errors.Is(err, expectedErr) {
			t.Errorf("expected error %v, got %v", expectedErr, err)
		}

		if path != "" {
			t.Errorf("expected empty path, got %s", path)
		}
	})
}

func TestCodeRepository_Delete(t *testing.T) {
	t.Run("successful deletion", func(t *testing.T) {
		root := t.TempDir()
		jobDir := filepath.Join(root, "job-123")

		if err := os.MkdirAll(jobDir, 0755); err != nil {
			t.Fatal(err)
		}

		filePath := filepath.Join(jobDir, "main.go")

		if err := os.WriteFile(filePath, []byte("package main"), 0644); err != nil {
			t.Fatal(err)
		}

		repository := CodeRepository{root: root}

		err := repository.Delete(filepath.ToSlash(filePath))

		if err != nil {
			t.Fatalf("expected no error, got %v", err)
		}

		if _, err := os.Stat(filePath); !os.IsNotExist(err) {
			t.Fatal("expected file to be deleted")
		}
	})

	t.Run("path outside storage root", func(t *testing.T) {
		root := t.TempDir()
		outsideFile := filepath.Join(t.TempDir(), "outside.go")

		if err := os.WriteFile(outsideFile, []byte("package main"), 0644); err != nil {
			t.Fatal(err)
		}

		repository := CodeRepository{root: root}

		err := repository.Delete(outsideFile)

		if err == nil {
			t.Fatal("expected error for path outside storage root")
		}
	})

	t.Run("storage root itself", func(t *testing.T) {
		root := t.TempDir()
		repository := CodeRepository{root: root}

		err := repository.Delete(root)

		if err == nil {
			t.Fatal("expected error when deleting storage root")
		}
	})

	t.Run("nonexistent file", func(t *testing.T) {
		root := t.TempDir()
		repository := CodeRepository{root: root}

		err := repository.Delete(filepath.Join(root, "missing.go"))

		if err == nil {
			t.Fatal("expected error for nonexistent file")
		}
	})

	t.Run("directory instead of regular file", func(t *testing.T) {
		root := t.TempDir()
		directory := filepath.Join(root, "job-123")

		if err := os.Mkdir(directory, 0755); err != nil {
			t.Fatal(err)
		}

		repository := CodeRepository{root: root}

		err := repository.Delete(directory)

		if err == nil {
			t.Fatal("expected error when deleting a directory")
		}
	})
}

func TestCodeRepository_DeleteAllCodeFiles(t *testing.T) {
	t.Run("successful deletion", func(t *testing.T) {
		root := t.TempDir()

		job1 := filepath.Join(root, "job-1")
		job2 := filepath.Join(root, "job-2", "nested")

		if err := os.MkdirAll(job1, 0755); err != nil {
			t.Fatal(err)
		}

		if err := os.MkdirAll(job2, 0755); err != nil {
			t.Fatal(err)
		}

		if err := os.WriteFile(filepath.Join(job1, "main.go"), []byte("code"), 0644); err != nil {
			t.Fatal(err)
		}

		if err := os.WriteFile(filepath.Join(job2, "main.py"), []byte("code"), 0644); err != nil {
			t.Fatal(err)
		}

		repository := CodeRepository{root: root}

		err := repository.DeleteAllCodeFiles()

		if err != nil {
			t.Fatalf("expected no error, got %v", err)
		}

		entries, err := os.ReadDir(root)
		if err != nil {
			t.Fatal(err)
		}

		if len(entries) != 0 {
			t.Fatalf("expected storage root to be empty, got %d entries", len(entries))
		}
	})

	t.Run("empty storage root", func(t *testing.T) {
		root := t.TempDir()
		repository := CodeRepository{root: root}

		err := repository.DeleteAllCodeFiles()

		if err != nil {
			t.Fatalf("expected no error, got %v", err)
		}
	})

	t.Run("nonexistent storage root", func(t *testing.T) {
		root := filepath.Join(t.TempDir(), "missing")
		repository := CodeRepository{root: root}

		err := repository.DeleteAllCodeFiles()

		if err != nil {
			t.Fatalf("expected no error for nonexistent root, got %v", err)
		}
	})
}

func TestCodeRepository_Delete_DefaultRoot(t *testing.T) {
	workingDir := t.TempDir()
	t.Chdir(workingDir)

	jobDir := filepath.Join("job", "job-123")
	if err := os.MkdirAll(jobDir, 0755); err != nil {
		t.Fatal(err)
	}

	filePath := filepath.Join(jobDir, "main.go")
	if err := os.WriteFile(filePath, []byte("package main"), 0644); err != nil {
		t.Fatal(err)
	}

	repository := CodeRepository{}

	err := repository.Delete(filePath)
	if err != nil {
		t.Fatalf("expected successful deletion using default root, got %v", err)
	}

	if _, err := os.Stat(filePath); !os.IsNotExist(err) {
		t.Fatal("expected file to be deleted")
	}
}

func TestCodeRepository_Delete_OpenRootError(t *testing.T) {
	parent := t.TempDir()
	root := filepath.Join(parent, "storage")

	// A regular file cannot be opened as a storage root.
	if err := os.WriteFile(root, []byte("not a directory"), 0644); err != nil {
		t.Fatal(err)
	}

	repository := CodeRepository{root: root}
	target := filepath.Join(root, "main.go")

	err := repository.Delete(target)

	if err == nil {
		t.Fatal("expected error when storage root cannot be opened")
	}
}

func TestCodeRepository_DeleteAllCodeFiles_DefaultRoot(t *testing.T) {
	workingDir := t.TempDir()
	t.Chdir(workingDir)

	jobDir := filepath.Join("job", "job-123")
	if err := os.MkdirAll(jobDir, 0755); err != nil {
		t.Fatal(err)
	}

	filePath := filepath.Join(jobDir, "main.go")
	if err := os.WriteFile(filePath, []byte("package main"), 0644); err != nil {
		t.Fatal(err)
	}

	repository := CodeRepository{}

	err := repository.DeleteAllCodeFiles()
	if err != nil {
		t.Fatalf("expected successful deletion using default root, got %v", err)
	}

	entries, err := os.ReadDir("job")
	if err != nil {
		t.Fatal(err)
	}

	if len(entries) != 0 {
		t.Fatalf("expected job directory to be empty, got %d entries", len(entries))
	}
}

func TestCodeRepository_DeleteAllCodeFiles_ReadDirError(t *testing.T) {
	parent := t.TempDir()
	root := filepath.Join(parent, "storage")

	// ReadDir must fail because the storage root is a regular file.
	if err := os.WriteFile(root, []byte("not a directory"), 0644); err != nil {
		t.Fatal(err)
	}

	repository := CodeRepository{root: root}

	err := repository.DeleteAllCodeFiles()

	if err == nil {
		t.Fatal("expected error when storage root is not a directory")
	}
}
