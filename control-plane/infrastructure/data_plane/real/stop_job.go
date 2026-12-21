package data_plane

import "fmt"

type deleteJob struct {
	client *dataPlaneClient
}

func newDeleteJob(client *dataPlaneClient) *deleteJob {
	return &deleteJob{client: client}
}

func (d *deleteJob) execute(jobID string) error {
	url := d.client.endpoint() + "/delete_job/" + jobID

	result, err := d.client.httpAdapter.Delete(url)
	if err != nil {
		return fmt.Errorf("failed to delete job: %w", err)
	}

	if result.StatusCode < 200 || result.StatusCode >= 300 {
		return fmt.Errorf(
			"delete job failed: HTTP %d: %s",
			result.StatusCode,
			string(result.Body),
		)
	}

	return nil
}
