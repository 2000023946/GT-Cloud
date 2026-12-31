export interface GetJobLogsResponse {
    StatusCode: number;
    IsError: boolean;
    Message: string;
    Stdout: string;
    Stderr: string;
    ErrorType: string;
}

export class HttpGetJobLogs {
    private readonly baseUrl: string;

    constructor(
        baseUrl: string = process.env.GTCLOUD_API_URL || "http://localhost:8080"
    ) {
        this.baseUrl = baseUrl;
    }

    async getJobLogs(jobId: string): Promise<GetJobLogsResponse> {
        const url = `${this.baseUrl}/jobs/${jobId}/logs`;

        const response = await fetch(url);
        const responseBody = await response.text();

        if (!response.ok) {
            let result: Partial<GetJobLogsResponse> = {};

            try {
                result = JSON.parse(responseBody);
            } catch {
                // Response body was not valid JSON.
            }

            throw new Error(
                `Failed to fetch logs for job ${jobId} (${response.status}): ${
                    JSON.stringify({
                        StatusCode: response.status,
                        IsError: true,
                        Message: result.Message || response.statusText,
                        ErrorType: result.ErrorType || "UNKNOWN",
                        Stdout: result.Stdout || "",
                        Stderr: result.Stderr || ""
                    })
                }`
            );
        }

        const result = JSON.parse(responseBody) as GetJobLogsResponse;

        result.StatusCode = response.status;

        if (result.IsError) {
            throw new Error(
                `Failed to retrieve logs for job ${jobId}: ${JSON.stringify(result)}`
            );
        }

        return result;
    }
}