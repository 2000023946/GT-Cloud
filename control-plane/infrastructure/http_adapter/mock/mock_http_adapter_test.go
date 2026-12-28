package http_adapter

import (
	"errors"
	"io"
	"reflect"
	"strings"
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

func TestMockHttpAdapter_Get(t *testing.T) {
	expectedResponse := application.HttpResponse{}

	mock := &MockHttpAdapter{}
	mock.GetMethod.ReturnValue = expectedResponse

	response, err := mock.Get("https://example.com")

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !reflect.DeepEqual(response, expectedResponse) {
		t.Fatalf("expected response %+v, got %+v", expectedResponse, response)
	}

	if !mock.GetMethod.Called {
		t.Fatal("expected GetMethod to be called")
	}

	if mock.GetMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.GetMethod.CallCount)
	}

	if mock.GetMethod.Inputs[0] != "https://example.com" {
		t.Fatalf("unexpected URL: %s", mock.GetMethod.Inputs[0])
	}
}

func TestMockHttpAdapter_GetError(t *testing.T) {
	expectedErr := errors.New("GET request failed")

	mock := &MockHttpAdapter{}
	mock.GetMethod.Err = expectedErr

	_, err := mock.Get("https://example.com")

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if !mock.GetMethod.Called {
		t.Fatal("expected GetMethod to be called")
	}
}

func TestMockHttpAdapter_GetCallback(t *testing.T) {
	expectedErr := errors.New("callback failed")

	mock := &MockHttpAdapter{}
	mock.GetMethod.Callback = func(url string) (application.HttpResponse, error) {
		if url != "https://example.com" {
			t.Errorf("unexpected URL: %s", url)
		}

		return application.HttpResponse{}, expectedErr
	}

	_, err := mock.Get("https://example.com")

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockHttpAdapter_Post(t *testing.T) {
	expectedResponse := application.HttpResponse{}
	body := `{"name":"test"}`

	mock := &MockHttpAdapter{}
	mock.PostMethod.ReturnValue = expectedResponse

	response, err := mock.Post(
		"https://example.com",
		"application/json",
		strings.NewReader(body),
	)

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !reflect.DeepEqual(response, expectedResponse) {
		t.Fatalf("expected response %+v, got %+v", expectedResponse, response)
	}

	if !mock.PostMethod.Called {
		t.Fatal("expected PostMethod to be called")
	}

	if mock.PostMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.PostMethod.CallCount)
	}

	input := mock.PostMethod.Inputs[0]

	if input.URL != "https://example.com" {
		t.Fatalf("expected URL https://example.com, got %s", input.URL)
	}

	if input.ContentType != "application/json" {
		t.Fatalf("expected content type application/json, got %s", input.ContentType)
	}

	if string(input.Body) != body {
		t.Fatalf("expected body %s, got %s", body, input.Body)
	}
}

func TestMockHttpAdapter_PostError(t *testing.T) {
	expectedErr := errors.New("POST request failed")

	mock := &MockHttpAdapter{}
	mock.PostMethod.Err = expectedErr

	_, err := mock.Post(
		"https://example.com",
		"application/json",
		strings.NewReader(`{}`),
	)

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if !mock.PostMethod.Called {
		t.Fatal("expected PostMethod to be called")
	}
}

func TestMockHttpAdapter_PostNilBody(t *testing.T) {
	mock := &MockHttpAdapter{}

	_, err := mock.Post(
		"https://example.com",
		"application/json",
		nil,
	)

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !mock.PostMethod.Called {
		t.Fatal("expected PostMethod to be called")
	}

	input := mock.PostMethod.Inputs[0]

	if input.Body != nil {
		t.Fatalf("expected nil body, got %v", input.Body)
	}
}

func TestMockHttpAdapter_PostCallback(t *testing.T) {
	expectedErr := errors.New("custom POST callback failed")

	mock := &MockHttpAdapter{}
	mock.PostMethod.Callback = func(input PostInput) (application.HttpResponse, error) {
		if input.URL != "https://example.com" {
			t.Errorf("unexpected URL: %s", input.URL)
		}

		if input.ContentType != "text/plain" {
			t.Errorf("unexpected content type: %s", input.ContentType)
		}

		if string(input.Body) != "hello" {
			t.Errorf("unexpected body: %s", input.Body)
		}

		return application.HttpResponse{}, expectedErr
	}

	_, err := mock.Post(
		"https://example.com",
		"text/plain",
		io.NopCloser(strings.NewReader("hello")),
	)

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}
}

func TestMockHttpAdapter_Delete(t *testing.T) {
	expectedResponse := application.HttpResponse{}

	mock := &MockHttpAdapter{}
	mock.DeleteMethod.ReturnValue = expectedResponse

	response, err := mock.Delete("https://example.com/jobs/job-123")

	if err != nil {
		t.Fatalf("expected no error, got %v", err)
	}

	if !reflect.DeepEqual(response, expectedResponse) {
		t.Fatalf("expected response %+v, got %+v", expectedResponse, response)
	}

	if !mock.DeleteMethod.Called {
		t.Fatal("expected DeleteMethod to be called")
	}

	if mock.DeleteMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.DeleteMethod.CallCount)
	}

	if mock.DeleteMethod.Inputs[0] != "https://example.com/jobs/job-123" {
		t.Fatalf("unexpected URL: %s", mock.DeleteMethod.Inputs[0])
	}
}

func TestMockHttpAdapter_DeleteError(t *testing.T) {
	expectedErr := errors.New("DELETE request failed")

	mock := &MockHttpAdapter{}
	mock.DeleteMethod.Err = expectedErr

	_, err := mock.Delete("https://example.com/jobs/job-123")

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if !mock.DeleteMethod.Called {
		t.Fatal("expected DeleteMethod to be called")
	}

	if mock.DeleteMethod.CallCount != 1 {
		t.Fatalf("expected 1 call, got %d", mock.DeleteMethod.CallCount)
	}
}

func TestMockHttpAdapter_DeleteCallback(t *testing.T) {
	expectedErr := errors.New("custom DELETE callback failed")

	mock := &MockHttpAdapter{}
	mock.DeleteMethod.Callback = func(url string) (application.HttpResponse, error) {
		if url != "https://example.com/jobs/job-123" {
			t.Errorf("unexpected URL: %s", url)
		}

		return application.HttpResponse{}, expectedErr
	}

	_, err := mock.Delete("https://example.com/jobs/job-123")

	if !errors.Is(err, expectedErr) {
		t.Fatalf("expected error %v, got %v", expectedErr, err)
	}

	if !mock.DeleteMethod.Called {
		t.Fatal("expected DeleteMethod to be called")
	}
}
