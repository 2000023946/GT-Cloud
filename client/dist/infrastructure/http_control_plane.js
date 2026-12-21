import { HttpGetJobs } from "./http_get_jobs.js";
import { HttpGetJobLogs } from "./http_get_job_logs.js";
import { HttpGetJobResources } from "./http_get_job_resources.js";
import { HttpStopJob } from "./http_stop_job.js";
import { HttpSubmitJob } from "./http_submit_job.js";
export class HttpControlPlane {
    baseUrl;
    submitJobController;
    stopJobController;
    getJobsController;
    getJobLogsController;
    getJobResourcesController;
    constructor(baseUrl = process.env.GTCLOUD_API_URL || "http://localhost:8080") {
        this.baseUrl = baseUrl;
        this.submitJobController = new HttpSubmitJob(baseUrl);
        this.stopJobController = new HttpStopJob(baseUrl);
        this.getJobsController = new HttpGetJobs(baseUrl);
        this.getJobLogsController = new HttpGetJobLogs(baseUrl);
        this.getJobResourcesController = new HttpGetJobResources(baseUrl);
    }
    async submitJob(job, file) {
        return await this.submitJobController.submitJob(job, file);
    }
    async getJob(jobId) {
        const jobs = await this.getJobsController.getJobs();
        const job = jobs.find((job) => job.id === jobId);
        if (!job) {
            throw new Error(`Job ${jobId} not found.`);
        }
        return job;
    }
    async listJobs() {
        return await this.getJobsController.getJobs();
    }
    async stopJob(jobId) {
        return await this.stopJobController.stopJob(jobId);
    }
    async getJobResource(jobId) {
        const result = await this.getJobResourcesController.getJobResources(jobId);
        return {
            cpu: result.CpuUsed,
            memory: result.MemoryUsed
        };
    }
    async getJobLogs(jobId) {
        const result = await this.getJobLogsController.getJobLogs(jobId);
        return [
            result.Stdout,
            result.Stderr
        ];
    }
}
