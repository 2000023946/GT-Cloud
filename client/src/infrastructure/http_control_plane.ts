
import { CodeFile } from "../domain/code_file/code_file.js";
import { Job } from "../domain/job/job.js";
import { Resource } from "../domain/resource/resource.js";
import { ControlPlane } from "../ports/control_plane.js";
import { HttpGetJobs } from "./http_get_jobs.js";
import { HttpGetJobLogs } from "./http_get_job_logs.js";
import { HttpGetJobResources } from "./http_get_job_resources.js";
import { HttpStopJob } from "./http_stop_job.js";
import { HttpSubmitJob } from "./http_submit_job.js";

export class HttpControlPlane implements ControlPlane {
    private readonly baseUrl: string;
    private readonly submitJobController: HttpSubmitJob;
    private readonly stopJobController: HttpStopJob;
    private readonly getJobsController: HttpGetJobs;
    private readonly getJobLogsController: HttpGetJobLogs;
    private readonly getJobResourcesController: HttpGetJobResources;

    constructor(baseUrl: string = process.env.GTCLOUD_API_URL || "http://localhost:8080") {
        this.baseUrl = baseUrl;
        this.submitJobController = new HttpSubmitJob(baseUrl);
        this.stopJobController = new HttpStopJob(baseUrl);
        this.getJobsController = new HttpGetJobs(baseUrl);
        this.getJobLogsController = new HttpGetJobLogs(baseUrl);
        this.getJobResourcesController = new HttpGetJobResources(baseUrl);
    }

    async submitJob(job: Job, file: CodeFile): Promise<Job> {
        return await this.submitJobController.submitJob(job, file);
    }

    async getJob(jobId: string): Promise<Job> {
        const jobs = await this.getJobsController.getJobs();

        const job = jobs.find((job) => job.id === jobId);

        if (!job) {
            throw new Error(`Job ${jobId} not found.`);
        }

        return job;
    }

    async listJobs(): Promise<Job[]> {
        return await this.getJobsController.getJobs();
    }

    async stopJob(jobId: string): Promise<void> {
        return await this.stopJobController.stopJob(jobId);
    }

    
    async getJobResource(jobId: string): Promise<Resource> {
        const result = await this.getJobResourcesController.getJobResources(jobId);

        return {
            cpu: result.CpuUsed,
            memory: result.MemoryUsed
        };
    }


    async getJobLogs(jobId: string): Promise<string[]> {
        const result = await this.getJobLogsController.getJobLogs(jobId);

        return [
            result.Stdout,
            result.Stderr
        ];
    }
}
