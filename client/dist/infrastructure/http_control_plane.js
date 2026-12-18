import { HttpSubmitJob } from "./http_submit_job.js";
export class HttpControlPlane {
    baseUrl;
    submitJobController;
    constructor(baseUrl = process.env.GTCLOUD_API_URL || "http://localhost:8080") {
        this.baseUrl = baseUrl;
        this.submitJobController = new HttpSubmitJob(baseUrl);
    }
    async submitJob(job, file) {
        return await this.submitJobController.submitJob(job, file);
    }
    async getJob(jobId) {
        console.log("ControlPlane: GetJob", jobId);
        throw new Error("Not implemented");
    }
    async listJobs() {
        console.log("ControlPlane: ListJobs");
        return [];
    }
    async stopJob(jobId) {
        console.log("ControlPlane: StopJob", jobId);
    }
    async getJobResource(jobId) {
        const response = await fetch(`${this.baseUrl}/jobs/${jobId}/resources`);
        if (!response.ok) {
            throw new Error(`Failed to fetch resources for job ${jobId}: ${response.statusText}`);
        }
        return response.json();
    }
    async getJobLogs(jobId) {
        const response = await fetch(`${this.baseUrl}/jobs/${jobId}/logs`);
        if (!response.ok) {
            throw new Error(`Failed to fetch logs for job ${jobId}: ${response.statusText}`);
        }
        return response.json();
    }
}
