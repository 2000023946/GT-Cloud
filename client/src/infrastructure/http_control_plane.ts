import { Job } from "../domain/job/job";
import { Resource } from "../domain/resource/resource";
import { ControlPlane } from "../ports/control_plane";

export class HttpControlPlane implements ControlPlane {
    private readonly baseUrl: string;

    constructor(baseUrl: string = process.env.GTCLOUD_API_URL || "http://localhost:8080") {
        this.baseUrl = baseUrl;
    }

    async submitJob(job: Job): Promise<Job> {
        console.log("ControlPlane: SubmitJob", job.id);
        return job;
    }

    async getJob(jobId: string): Promise<Job> {
        console.log("ControlPlane: GetJob", jobId);

        throw new Error("Not implemented");
    }

    async listJobs(): Promise<Job[]> {
        console.log("ControlPlane: ListJobs");

        return [];
    }

    async stopJob(jobId: string): Promise<void> {
        console.log("ControlPlane: StopJob", jobId);
    }

    async getJobResource(jobId: string): Promise<Resource> {
        const response = await fetch(`${this.baseUrl}/jobs/${jobId}/resources`);
        if (!response.ok) {
            throw new Error(`Failed to fetch resources for job ${jobId}: ${response.statusText}`);
        }
        return response.json() as Promise<Resource>;
    }

    async getJobLogs(jobId: string): Promise<string[]> {
        const response = await fetch(`${this.baseUrl}/jobs/${jobId}/logs`);
        if (!response.ok) {
            throw new Error(`Failed to fetch logs for job ${jobId}: ${response.statusText}`);
        }
        return response.json() as Promise<string[]>;
    }
}