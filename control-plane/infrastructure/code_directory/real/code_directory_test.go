package code_directory

import (
	"errors"
	"os"
	"path/filepath"
	"reflect"
	"testing"
)

// These tests exercise real temporary directories and inject only the failure.
type FailingDirectoryFS struct {
	LocalDirectoryFS
	mkdir  func(string, os.FileMode) error
	remove func(string) error
	stat   func(string) (os.FileInfo, error)
}

func (f FailingDirectoryFS) Mkdir(path string, mode os.FileMode) error {
	if f.mkdir != nil {
		return f.mkdir(path, mode)
	}
	return f.LocalDirectoryFS.Mkdir(path, mode)
}
func (f FailingDirectoryFS) Remove(path string) error {
	if f.remove != nil {
		return f.remove(path)
	}
	return f.LocalDirectoryFS.Remove(path)
}
func (f FailingDirectoryFS) Stat(path string) (os.FileInfo, error) {
	if f.stat != nil {
		return f.stat(path)
	}
	return f.LocalDirectoryFS.Stat(path)
}

func TestCodeDirectorySuccessAndExistingData(t *testing.T) {
	base := t.TempDir()
	keep := filepath.Join(base, "keep.txt")
	if err := os.WriteFile(keep, []byte("keep"), 0600); err != nil {
		t.Fatal(err)
	}
	root := filepath.Join(base, "one", "two")
	for _, path := range []string{root, root, base} {
		if err := CreateCodeDirectory(path, LocalDirectoryFS{}); err != nil {
			t.Fatal(err)
		}
	}
	if info, err := os.Stat(root); err != nil || !info.IsDir() {
		t.Fatalf("missing directory: %v", err)
	}
	if data, err := os.ReadFile(keep); err != nil || string(data) != "keep" {
		t.Fatalf("existing data changed: %v", err)
	}
}

func TestCodeDirectoryRollsBackOnlyCreatedDirectories(t *testing.T) {
	base := t.TempDir()
	one := filepath.Join(base, "one")
	two := filepath.Join(one, "two")
	root := filepath.Join(two, "three")
	failure := errors.New("injected creation failure")
	var removed []string
	filesystem := FailingDirectoryFS{
		mkdir: func(path string, mode os.FileMode) error {
			if path == root {
				return failure
			}
			return os.Mkdir(path, mode)
		},
		remove: func(path string) error { removed = append(removed, path); return os.Remove(path) },
	}
	if err := CreateCodeDirectory(root, filesystem); !errors.Is(err, failure) {
		t.Fatalf("lost creation error: %v", err)
	}
	if !reflect.DeepEqual(removed, []string{two, one}) {
		t.Fatalf("wrong rollback order: %v", removed)
	}
	if _, err := os.Stat(one); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("created parent remains: %v", err)
	}
	if _, err := os.Stat(base); err != nil {
		t.Fatal("removed preexisting parent", err)
	}
}

func TestCodeDirectoryPreservesNonemptyDirectory(t *testing.T) {
	base := t.TempDir()
	one := filepath.Join(base, "one")
	root := filepath.Join(one, "two")
	keep := filepath.Join(one, "keep.txt")
	failure := errors.New("injected creation failure")
	filesystem := FailingDirectoryFS{mkdir: func(path string, mode os.FileMode) error {
		if path == root {
			if err := os.WriteFile(keep, []byte("keep"), 0600); err != nil {
				t.Fatal(err)
			}
			return failure
		}
		return os.Mkdir(path, mode)
	}}
	err := CreateCodeDirectory(root, filesystem)
	if !errors.Is(err, failure) {
		t.Fatalf("lost creation error: %v", err)
	}
	if data, err := os.ReadFile(keep); err != nil || string(data) != "keep" {
		t.Fatalf("deleted intervening data: %v", err)
	}
	// Both the failed creation and failed rollback must be visible to the caller.
	var pathErr *os.PathError
	if !errors.As(err, &pathErr) || pathErr.Op != "remove" {
		t.Fatalf("missing rollback error: %v", err)
	}
}

func TestCodeDirectoryJoinsCleanupFailure(t *testing.T) {
	base := t.TempDir()
	root := filepath.Join(base, "one", "two")
	creationError := errors.New("create failed")
	cleanupError := errors.New("remove failed")
	filesystem := FailingDirectoryFS{
		mkdir: func(path string, mode os.FileMode) error {
			if path == root {
				return creationError
			}
			return os.Mkdir(path, mode)
		},
		remove: func(string) error { return cleanupError },
	}
	err := CreateCodeDirectory(root, filesystem)
	if !errors.Is(err, creationError) || !errors.Is(err, cleanupError) {
		t.Fatalf("missing joined errors: %v", err)
	}
}

func TestCodeDirectoryConcurrentCreationIsNotOwned(t *testing.T) {
	for _, raceFile := range []bool{false, true} {
		t.Run(map[bool]string{false: "directory", true: "file"}[raceFile], func(t *testing.T) {
			base := t.TempDir()
			one := filepath.Join(base, "one")
			root := filepath.Join(one, "two")
			failure := errors.New("later failure")
			filesystem := FailingDirectoryFS{mkdir: func(path string, mode os.FileMode) error {
				if path == one {
					var err error
					if raceFile {
						err = os.WriteFile(one, []byte("keep"), 0600)
					} else {
						err = os.Mkdir(one, mode)
					}
					if err != nil {
						t.Fatal(err)
					}
					return os.ErrExist
				}
				return failure
			}}
			if err := CreateCodeDirectory(root, filesystem); err == nil {
				t.Fatal("expected failure")
			}
			if _, err := os.Stat(one); err != nil {
				t.Fatal("removed concurrently created entry", err)
			}
		})
	}
}

func TestCodeDirectoryInspectionAndFirstCreationErrors(t *testing.T) {
	base := t.TempDir()
	failure := errors.New("inspection failed")
	filesystem := FailingDirectoryFS{stat: func(string) (os.FileInfo, error) { return nil, failure }}
	if err := CreateCodeDirectory(base, filesystem); !errors.Is(err, failure) {
		t.Fatal(err)
	}
	filesystem = FailingDirectoryFS{stat: func(string) (os.FileInfo, error) { return nil, os.ErrNotExist }}
	if err := CreateCodeDirectory(filepath.VolumeName(base)+string(filepath.Separator), filesystem); !errors.Is(err, os.ErrNotExist) {
		t.Fatal(err)
	}
	filesystem = FailingDirectoryFS{mkdir: func(string, os.FileMode) error { return failure }}
	if err := CreateCodeDirectory(filepath.Join(base, "new"), filesystem); !errors.Is(err, failure) {
		t.Fatal(err)
	}
}

func TestRollbackAlreadyRemovedDirectory(t *testing.T) {
	if err := rollbackDirectories([]string{filepath.Join(t.TempDir(), "missing")}, LocalDirectoryFS{}); err != nil {
		t.Fatal(err)
	}
}
