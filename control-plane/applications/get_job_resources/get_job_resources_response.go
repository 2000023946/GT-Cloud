package get_job_resources

type GetJobResourcesErrorType string

const (
	GetJobResourcesServiceRetrievalFailed GetJobResourcesErrorType = "SERVICE_RETRIEVAL_FAILED"
	GetJobResourcesDataPlaneFailed        GetJobResourcesErrorType = "DATA_PLANE_FAILED"
)

type GetJobResourcesResponse struct {
	CpuUsed    float32
	MemoryUsed float32
	CpuMax     float32
	MemoryMax  float32
	IsError    bool
	Message    string
	ErrorType  GetJobResourcesErrorType
}

func GetJobResourcesResponseSuccess(
	cpuUsed float32,
	memoryUsed float32,
	cpuMax float32,
	memoryMax float32,
) GetJobResourcesResponse {
	return GetJobResourcesResponse{
		CpuUsed:    cpuUsed,
		MemoryUsed: memoryUsed,
		CpuMax:     cpuMax,
		MemoryMax:  memoryMax,
		IsError:    false,
		Message:    "",
	}
}

func GetJobResourcesResponseError(
	message string,
	errorType GetJobResourcesErrorType,
) GetJobResourcesResponse {
	return GetJobResourcesResponse{
		IsError:   true,
		Message:   message,
		ErrorType: errorType,
	}
}
