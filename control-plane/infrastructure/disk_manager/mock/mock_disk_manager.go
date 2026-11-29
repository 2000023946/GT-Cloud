package disk_manager

import (
	"io"
	"os"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/mock_method"
)

type WriteFileInput struct {
	Name string
	Data []byte
	Perm os.FileMode
}

type MockDiskManager struct {
	ReadMethod  mock_method.MockMethod[io.Reader, []byte]
	WriteMethod mock_method.MockMethod[WriteFileInput, struct{}]
}

func (m *MockDiskManager) ReadAll(r io.Reader) ([]byte, error) {
	result, err := m.ReadMethod.Execute(r)

	if err != nil || m.ReadMethod.Callback != nil || m.ReadMethod.ReturnValue != nil {
		return result, err
	}

	return io.ReadAll(r)
}

func (m *MockDiskManager) WriteFile(name string, data []byte, perm os.FileMode) error {
	input := WriteFileInput{
		Name: name,
		Data: data,
		Perm: perm,
	}

	_, err := m.WriteMethod.Execute(input)
	return err
}
