package code_directory

import (
	"errors"
	"fmt"
	"os"
	"path/filepath"
)

// directoryFS permits deterministic failure tests without global OS overrides.
type DirectoryFS interface {
	Stat(string) (os.FileInfo, error)
	Mkdir(string, os.FileMode) error
	Remove(string) error
}

type LocalDirectoryFS struct{}

func (LocalDirectoryFS) Stat(path string) (os.FileInfo, error)     { return os.Stat(path) }
func (LocalDirectoryFS) Mkdir(path string, mode os.FileMode) error { return os.Mkdir(path, mode) }
func (LocalDirectoryFS) Remove(path string) error                  { return os.Remove(path) }

// createCodeDirectory expects an absolute path. Success retains the directories.
// On failure it rolls back only directories whose Mkdir calls succeeded here.
func CreateCodeDirectory(root string, filesystem DirectoryFS) error {
	var missing []string
	for path := root; ; path = filepath.Dir(path) {
		info, err := filesystem.Stat(path)
		if err == nil {
			if !info.IsDir() {
				return fmt.Errorf("%q is not a directory", path)
			}
			break
		}
		if !errors.Is(err, os.ErrNotExist) || filepath.Dir(path) == path {
			return fmt.Errorf("inspect directory %q: %w", path, err)
		}
		missing = append(missing, path)
	}

	var created []string
	for i := len(missing) - 1; i >= 0; i-- {
		path := missing[i]
		if err := filesystem.Mkdir(path, 0755); err != nil {
			// A concurrent creator owns this directory, so never add it to rollback.
			if errors.Is(err, os.ErrExist) {
				if info, statErr := filesystem.Stat(path); statErr == nil && info.IsDir() {
					continue
				}
			}
			return errors.Join(fmt.Errorf("create directory %q: %w", path, err), rollbackDirectories(created, filesystem))
		}
		created = append(created, path)
	}
	return nil
}

func rollbackDirectories(created []string, filesystem DirectoryFS) error {
	var failures []error
	for i := len(created) - 1; i >= 0; i-- {
		// Remove, unlike RemoveAll, refuses to delete a nonempty directory.
		if err := filesystem.Remove(created[i]); err != nil && !errors.Is(err, os.ErrNotExist) {
			failures = append(failures, fmt.Errorf("rollback directory %q: %w", created[i], err))
		}
	}
	return errors.Join(failures...)
}
