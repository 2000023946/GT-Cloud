package http_adapter

import (
	"io"
	"net/http"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

type HttpAdapter struct {
	diskManager application.IDiskManager
	client *http.Client
}

func New(diskManager application.IDiskManager, client *http.Client) *HttpAdapter {
	return &HttpAdapter{diskManager: diskManager, client: client}
}

func (s *HttpAdapter) httpClient() *http.Client {
	if s.client != nil {
		return s.client
	}
	return http.DefaultClient
}

func (s *HttpAdapter) Post(url string, contentType string, body io.Reader) (application.HttpResponse, error) {
	response, err := s.httpClient().Post(url, contentType, body)
	if err != nil {
		return application.HttpResponse{}, err
	}
	defer response.Body.Close()
	rawBody, err := s.diskManager.ReadAll(response.Body)
	if err != nil {
		return application.HttpResponse{}, err
	}
	return application.HttpResponse{
		StatusCode: response.StatusCode,
		Body:       rawBody,
	}, nil
}

func (s *HttpAdapter) Get(url string) (application.HttpResponse, error) {
	response, err := s.httpClient().Get(url)
	if err != nil {
		return application.HttpResponse{}, err
	}
	defer response.Body.Close()

	rawBody, err := s.diskManager.ReadAll(response.Body)
	if err != nil {
		return application.HttpResponse{}, err
	}

	return application.HttpResponse{
		StatusCode: response.StatusCode,
		Body:       rawBody,
	}, nil

}

func (s *HttpAdapter) Delete(url string) (application.HttpResponse, error) {
	request, err := http.NewRequest(http.MethodDelete, url, nil)
	if err != nil {
		return application.HttpResponse{}, err
	}

	response, err := s.httpClient().Do(request)
	if err != nil {
		return application.HttpResponse{}, err
	}
	defer response.Body.Close()

	rawBody, err := s.diskManager.ReadAll(response.Body)
	if err != nil {
		return application.HttpResponse{}, err
	}

	return application.HttpResponse{
		StatusCode: response.StatusCode,
		Body:       rawBody,
	}, nil
}
