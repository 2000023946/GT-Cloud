
import { CodeFile } from "../domain/code_file/code_file.js";
import { Job } from "../domain/job/job.js";
import { Resource } from "../domain/resource/resource.js";
import { ControlPlane } from "../ports/control_plane.js";
import { GetJobsResponse, HttpGetJobs } from "./http_get_jobs.js";
import { GetJobLogsResponse, HttpGetJobLogs } from "./http_get_job_logs.js";
import { GetJobResourcesResponse, HttpGetJobResources } from "./http_get_job_resources.js";
import { HttpStopJob, StopJobResponse } from "./http_stop_job.js";
import { HttpSubmitJob, SubmitJobResponse } from "./http_submit_job.js";
import { HttpClean } from "./http_clean.js";

export class HttpControlPlane implements ControlPlane {
    private readonly baseUrl: string;
    private readonly submitJobController: HttpSubmitJob;
    private readonly stopJobController: HttpStopJob;
    private readonly getJobsController: HttpGetJobs;
    private readonly getJobLogsController: HttpGetJobLogs;
    private readonly getJobResourcesController: HttpGetJobResources;
    private readonly resetController: HttpClean; // Placeholder for the reset controller

    constructor(baseUrl: string = process.env.GTCLOUD_API_URL || "http://localhost:8080") {
        this.baseUrl = baseUrl;
        this.submitJobController = new HttpSubmitJob(baseUrl);
        this.stopJobController = new HttpStopJob(baseUrl);
        this.getJobsController = new HttpGetJobs(baseUrl);
        this.getJobLogsController = new HttpGetJobLogs(baseUrl);
        this.getJobResourcesController = new HttpGetJobResources(baseUrl);
        this.resetController = new HttpClean(baseUrl);
    }

    async submitJob(job: Job, file: CodeFile): Promise<SubmitJobResponse> {
        return await this.submitJobController.submitJob(job, file);
    }

    async getJob(jobId: string): Promise<Job> {
        return null as any; // Placeholder implementation
    }

    async listJobs(): Promise<GetJobsResponse> {
        return await this.getJobsController.getJobs();
    }

    async stopJob(jobId: string): Promise<StopJobResponse> {
        return await this.stopJobController.stopJob(jobId);
    }

    
    async getJobResource(jobId: string): Promise<GetJobResourcesResponse> {
        return await this.getJobResourcesController.getJobResources(jobId);
    }


    async getJobLogs(jobId: string): Promise<GetJobLogsResponse> {
        return await this.getJobLogsController.getJobLogs(jobId);
    }

    async reset(): Promise<void> {
        await this.resetController.clean();
    }
}

