export interface GetJobResourcesResponse {
    StatusCode: number;
    CpuUsed: number;
    MemoryUsed: number;
    CpuMax: number;
    MemoryMax: number;
    IsError: boolean;
    Message: string;
    ErrorType: string;
}

export class HttpGetJobResources {
    private readonly baseUrl: string;

    constructor(
        baseUrl: string = process.env.GTCLOUD_API_URL || "http://localhost:8080"
    ) {
        this.baseUrl = baseUrl;
    }

    async getJobResources(jobId: string): Promise<GetJobResourcesResponse> {
        const url = `${this.baseUrl}/jobs/${jobId}/resources`;

        const response = await fetch(url);
        const responseBody = await response.text();

        if (!response.ok) {
            throw new Error(
                `Failed to fetch resources for job ${jobId} (${response.status}): ${
                    responseBody || response.statusText
                }`
            );
        }

        const result = JSON.parse(responseBody) as GetJobResourcesResponse;

        result.StatusCode = response.status;

        if (result.IsError) {
            throw new Error(JSON.stringify(result));
        }

        return result;
    }
}