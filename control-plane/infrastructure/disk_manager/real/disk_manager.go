package disk_manager

import (
	"io"
	"os"
	"path/filepath"
)

type DiskManager struct {
}

func (s *DiskManager) ReadAll(r io.Reader) ([]byte, error) {
	return io.ReadAll(r)
}

func (s *DiskManager) WriteFile(name string, data []byte, perm os.FileMode) error {
	if err := os.MkdirAll(filepath.Dir(name), 0755); err != nil {
		return err
	}
	return os.WriteFile(name, data, perm)
}

func (s *DiskManager) ReadFile(name string) ([]byte, error) {
	return os.ReadFile(name)
}
