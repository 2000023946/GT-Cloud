package get_job_logs

type GetJobLogsResponse struct {
	IsError bool
	Message string
	stdout  string
	stderr  string
}

func GetJobLogsResponseSuccess(stdout string, stderr string) GetJobLogsResponse {
	return GetJobLogsResponse{stdout: stdout, stderr: stderr, Message: "", IsError: false}
}

func GetJobLogsResponseError(message string) GetJobLogsResponse {
	return GetJobLogsResponse{IsError: true, Message: message, stdout: "", stderr: ""}
}
