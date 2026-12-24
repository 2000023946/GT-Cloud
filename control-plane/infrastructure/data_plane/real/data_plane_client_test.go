package data_plane

import (
	"testing"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/globals"
	http_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/http_adapter/mock"
	json_adapter "github.gatech.edu/mabucar3/GT-Cloud/control-plane/infrastructure/json_adapter/mock"
)

func TestNewDataPlaneClient(t *testing.T) {
	httpAdapter := &http_adapter.MockHttpAdapter{}
	jsonAdapter := &json_adapter.MockJsonAdapter{}

	client := newDataPlaneClient(
		"http://localhost:8000",
		jsonAdapter,
		httpAdapter,
	)

	if client.baseURL != "http://localhost:8000" {
		t.Errorf("expected base URL http://localhost:8000, got %s", client.baseURL)
	}

	if client.httpAdapter != httpAdapter {
		t.Error("expected HTTP adapter to be assigned")
	}

	if client.jsonAdapter != jsonAdapter {
		t.Error("expected JSON adapter to be assigned")
	}
}

func TestDataPlaneClientEndpointUsesCustomURL(t *testing.T) {
	client := newDataPlaneClient(
		"http://localhost:8000",
		&json_adapter.MockJsonAdapter{},
		&http_adapter.MockHttpAdapter{},
	)

	expected := "http://localhost:8000"

	if actual := client.endpoint(); actual != expected {
		t.Errorf("expected endpoint %s, got %s", expected, actual)
	}
}

func TestDataPlaneClientEndpointUsesDefaultURL(t *testing.T) {
	client := newDataPlaneClient(
		"",
		&json_adapter.MockJsonAdapter{},
		&http_adapter.MockHttpAdapter{},
	)

	expected := globals.DataPlaneUrl

	if actual := client.endpoint(); actual != expected {
		t.Errorf("expected endpoint %s, got %s", expected, actual)
	}
}
