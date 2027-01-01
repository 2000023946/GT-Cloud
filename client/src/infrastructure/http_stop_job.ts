export interface StopJobResponse {
    StatusCode: number;
    IsSuccess: boolean;
    IsError: boolean;
    Message: string;
    ErrorType: string;
}

export class HttpStopJob {
    private readonly baseUrl: string;

    constructor(
        baseUrl: string = process.env.GTCLOUD_API_URL || "http://localhost:8080"
    ) {
        this.baseUrl = baseUrl;
    }

    async stopJob(jobId: string): Promise<StopJobResponse> {
        const url = `${this.baseUrl}/jobs/${encodeURIComponent(jobId)}`;

        const response = await fetch(url, {
            method: "DELETE",
        });

        const responseBody = await response.text();

        if (!response.ok) {
            let result: Partial<StopJobResponse> = {};

            try {
                result = JSON.parse(responseBody);
            } catch {
                // Response body was not valid JSON.
            }

            throw new Error(
                JSON.stringify({
                    StatusCode: response.status,
                    IsSuccess: false,
                    IsError: true,
                    Message: result.Message || responseBody || response.statusText,
                    ErrorType: result.ErrorType || "UNKNOWN",
                })
            );
        }

        const result = JSON.parse(responseBody) as StopJobResponse;

        result.StatusCode = response.status;

        return result;
    }
}