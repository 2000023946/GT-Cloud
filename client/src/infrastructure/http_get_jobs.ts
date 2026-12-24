import { Job } from "../domain/job/job.js";
interface GetJobsResponse {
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

    async getJobs(): Promise<Job[]> {
        console.log("\n========== HTTP GET JOBS ==========");

        const url = `${this.baseUrl}/jobs`;

        console.log("[HttpGetJobs] URL:", url);
        console.log("[HttpGetJobs] Method: GET");

        const response = await fetch(url);

        const responseBody = await response.text();

        console.log("[HttpGetJobs] Status:", response.status);
        console.log("[HttpGetJobs] Response body:", responseBody);

        if (!response.ok) {
            throw new Error(
                `Failed to fetch jobs (${response.status}): ${
                    responseBody || response.statusText
                }`
            );
        }

        const result = JSON.parse(responseBody) as GetJobsResponse;

        if (result.IsError) {
            throw new Error(`Failed to retrieve jobs: ${result.Message}`);
        }

        return result.Jobs.map((returnedJob) => ({
            id: returnedJob.JobId,
            app: {} as Job["app"],
            status: {} as Job["status"],
            resources: {} as Job["resources"],
            network: [],
        }));
    }
}