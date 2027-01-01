package code_repository

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"

	"github.com/google/uuid"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

type CodeRepository struct {
	diskManager application.IDiskManager
	root        string
}

// New uses a prevalidated storage root supplied by Bootstrap.
func New(diskManager application.IDiskManager, root string) *CodeRepository {
	return &CodeRepository{diskManager: diskManager, root: root}
}

func (s *CodeRepository) Save(codeFile application.IFile) (string, error) {

	if codeFile == nil {
		return "", fmt.Errorf("code file is required")
	}
	// extract the file name and the file
	fileName := codeFile.Filename()
	if fileName == "" || fileName == "." || fileName == ".." || strings.ContainsAny(fileName, "/\\:") {
		return "", fmt.Errorf("code filename must be a basename")
	}
	//save the file to the disk of path job/id/file_name.
	// get teh file
	file, err := codeFile.Open()
	if err != nil {
		return "", err
	}
	defer file.Close()
	// get the content of the file
	content, err := s.diskManager.ReadAll(file)
	if err != nil {
		return "", err
	}
	root := s.root
	if root == "" {
		root = "job"
	}
	codePath := filepath.ToSlash(filepath.Join(root, uuid.New().String(), fileName))
	err = s.diskManager.WriteFile(codePath, content, 0644)
	if err != nil {
		return "", err
	}

	return codePath, nil
}

// Delete only removes one stored file
func (s *CodeRepository) Delete(path string) error {
	root := s.root
	if root == "" {
		root = "job"
	}
	absoluteRoot, err := filepath.Abs(root)
	if err != nil {
		return err
	}
	absolutePath, err := filepath.Abs(path)
	if err != nil {
		return err
	}
	relative, err := filepath.Rel(absoluteRoot, absolutePath)
	if err != nil || relative == "." || relative == ".." || strings.HasPrefix(relative, ".."+string(filepath.Separator)) {
		return fmt.Errorf("code path must be inside storage root")
	}
	storage, err := os.OpenRoot(absoluteRoot)
	if err != nil {
		return err
	}
	defer storage.Close()
	info, err := storage.Lstat(relative)
	if err != nil {
		return err
	}
	if !info.Mode().IsRegular() {
		return fmt.Errorf("code path must be a regular file")
	}
	return storage.Remove(relative)
}

// DeleteAllCodeFiles removes all stored job code files and their directories.
func (s *CodeRepository) DeleteAllCodeFiles() error {
	root := s.root
	if root == "" {
		root = "job"
	}

	absoluteRoot, err := filepath.Abs(root)
	if err != nil {
		return err
	}

	entries, err := os.ReadDir(absoluteRoot)
	if err != nil {
		if os.IsNotExist(err) {
			return nil
		}
		return err
	}

	storage, err := os.OpenRoot(absoluteRoot)
	if err != nil {
		return err
	}
	defer storage.Close()

	for _, entry := range entries {
		if err := storage.RemoveAll(entry.Name()); err != nil {
			return fmt.Errorf("failed to delete %q: %w", entry.Name(), err)
		}
	}

	return nil
}
