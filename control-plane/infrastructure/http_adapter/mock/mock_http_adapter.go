package http_adapter

import (
	"io"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/mock_method"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

type PostInput struct {
	URL         string
	ContentType string
	Body        []byte
}

type MockHttpAdapter struct {
	GetMethod    mock_method.MockMethod[string, application.HttpResponse]
	PostMethod   mock_method.MockMethod[PostInput, application.HttpResponse]
	DeleteMethod mock_method.MockMethod[string, application.HttpResponse]
}

func (m *MockHttpAdapter) Get(url string) (application.HttpResponse, error) {
	return m.GetMethod.Execute(url)
}

func (m *MockHttpAdapter) Delete(url string) (application.HttpResponse, error) {
	return m.DeleteMethod.Execute(url)
}

func (m *MockHttpAdapter) Post(url string, contentType string, body io.Reader) (application.HttpResponse, error) {
	var bodyBytes []byte

	if body != nil {
		bodyBytes, _ = io.ReadAll(body)
	}

	input := PostInput{
		URL:         url,
		ContentType: contentType,
		Body:        bodyBytes,
	}

	return m.PostMethod.Execute(input)
}
