import { CodeFile } from "../domain/code_file/code_file.js";
import { Job } from "../domain/job/job.js";
import { Resource } from "../domain/resource/resource.js";
import { ControlPlane } from "../ports/control_plane.js";
import { HttpSubmitJob } from "./http_submit_job.js";

export class HttpControlPlane implements ControlPlane {
    private readonly baseUrl: string;
    private readonly submitJobController: HttpSubmitJob;
    constructor(baseUrl: string = process.env.GTCLOUD_API_URL || "http://localhost:8080") {
        this.baseUrl = baseUrl;
        this.submitJobController = new HttpSubmitJob(baseUrl);
    }

    async submitJob(job: Job, file: CodeFile): Promise<Job> {
        return await this.submitJobController.submitJob(job, file);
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