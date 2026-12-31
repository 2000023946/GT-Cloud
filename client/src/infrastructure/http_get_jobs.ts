import { Job } from "../domain/job/job.js";

export interface GetJobsResponse {
    StatusCode: number;
    Jobs: { JobId: string }[];
    IsError: boolean;
    Message: string;
    ErrorType: string;
}

export class HttpGetJobs {
    private readonly baseUrl: string;

    constructor(
        baseUrl: string = process.env.GTCLOUD_API_URL || "http://localhost:8080"
    ) {
        this.baseUrl = baseUrl;
    }

    async getJobs(): Promise<GetJobsResponse> {
        const url = `${this.baseUrl}/jobs`;

        const response = await fetch(url);
        const responseBody = await response.text();

        if (!response.ok) {
            throw new Error(
                `Failed to fetch jobs (${response.status}): ${
                    responseBody || response.statusText
                }`
            );
        }

        const result = JSON.parse(responseBody) as GetJobsResponse;

        result.StatusCode = response.status;

        if (result.IsError) {
            throw new Error(JSON.stringify(result));
        }

        return {
            ...result,
            Jobs: result.Jobs.map((returnedJob) => ({
                JobId: returnedJob.JobId,
            })),
        };
    }
}