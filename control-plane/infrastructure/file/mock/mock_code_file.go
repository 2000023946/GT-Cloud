package file

import (
	"mime/multipart"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/mock_method"
)

type MockCodeFile struct {
	FilenameMethod mock_method.MockMethod[struct{}, string]
	OpenMethod     mock_method.MockMethod[struct{}, multipart.File]
	SizeMethod     mock_method.MockMethod[struct{}, int]
}

func CreateMockCodeFile(filename string, size int) MockCodeFile {
	mock := MockCodeFile{}

	mock.FilenameMethod.ReturnValue = filename
	mock.SizeMethod.ReturnValue = size

	return mock
}

func (m *MockCodeFile) Filename() string {
	result, _ := m.FilenameMethod.Execute(struct{}{})
	return result
}

func (m *MockCodeFile) Open() (multipart.File, error) {
	return m.OpenMethod.Execute(struct{}{})
}

func (m *MockCodeFile) Size() int {
	result, _ := m.SizeMethod.Execute(struct{}{})
	return result
}
