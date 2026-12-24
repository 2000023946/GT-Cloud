package code_directory

import (
	"os"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/mock_method"
)

type MkdirInput struct {
	Path string
	Mode os.FileMode
}

type MockDirectoryFS struct {
	StatMock   mock_method.MockMethod[string, os.FileInfo]
	MkdirMock  mock_method.MockMethod[MkdirInput, struct{}]
	RemoveMock mock_method.MockMethod[string, struct{}]
}

func (m *MockDirectoryFS) Stat(path string) (os.FileInfo, error) {
	return m.StatMock.Execute(path)
}

func (m *MockDirectoryFS) Mkdir(path string, mode os.FileMode) error {
	_, err := m.MkdirMock.Execute(MkdirInput{Path: path, Mode: mode})
	return err
}

func (m *MockDirectoryFS) Remove(path string) error {
	_, err := m.RemoveMock.Execute(path)
	return err
}
