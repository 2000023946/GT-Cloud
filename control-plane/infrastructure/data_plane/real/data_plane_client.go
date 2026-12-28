package data_plane

import (
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/domain/globals"
	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

type dataPlaneClient struct {
	jsonAdapter application.IJsonAdapter
	httpAdapter application.IHttpAdapter
	baseURL     string
}

func newDataPlaneClient(
	baseURL string,
	jsonAdapter application.IJsonAdapter,
	httpAdapter application.IHttpAdapter,
) *dataPlaneClient {
	return &dataPlaneClient{
		baseURL:     baseURL,
		jsonAdapter: jsonAdapter,
		httpAdapter: httpAdapter,
	}
}

func (c *dataPlaneClient) endpoint() string {
	if c.baseURL != "" {
		return c.baseURL
	}

	return globals.DataPlaneUrl
}
