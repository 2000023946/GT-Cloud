package code_repository

import (
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/mock_method"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

type MockCodeRepository struct {
	SaveMethod               mock_method.MockMethod[application.IFile, string]
	DeleteMethod             mock_method.MockMethod[string, struct{}]
	DeleteAllCodeFilesMethod mock_method.MockMethod[struct{}, struct{}]
}

func (m *MockCodeRepository) Save(codeFile application.IFile) (string, error) {
	return m.SaveMethod.Execute(codeFile)
}

func (m *MockCodeRepository) Delete(path string) error {
	_, err := m.DeleteMethod.Execute(path)
	return err
}

func (m *MockCodeRepository) DeleteAllCodeFiles() error {
	_, err := m.DeleteAllCodeFilesMethod.Execute(struct{}{})
	return err
}
