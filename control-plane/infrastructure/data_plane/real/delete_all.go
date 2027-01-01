package data_plane

import (
	"fmt"

	"github.gatech.edu/mabucar3/GT-Cloud/control-plane/ports/application"
)

type DeleteAllJobs struct {
	client *dataPlaneClient
}

func newDeleteAllJobs(client *dataPlaneClient) *DeleteAllJobs {
	return &DeleteAllJobs{client: client}
}

func (d *DeleteAllJobs) execute() error {
	url := d.client.endpoint() + "/reset"

	result, err := d.client.httpAdapter.Delete(url)
	if err != nil {
		return fmt.Errorf("failed to reset system: %w", err)
	}

	if result.StatusCode < 200 || result.StatusCode >= 300 {
		return &application.DataPlaneError{
			StatusCode: result.StatusCode,
			Body:       string(result.Body),
		}
	}

	return nil
}
