import { Job } from "../domain/job/job.js";
import { GetJobService } from "../application/get_job/get_job.js";
import { ListJobsService } from "../application/list_jobs/list_jobs.js";
import { StopJobService } from "../application/stop_job/stop_job.js";
import { SubmitJobService } from "../application/submit_job/submit_job.js";
import { GetJobResourceService } from "../application/get_job_resource/get_job_resource.js";
import { GetJobLogsService } from "../application/get_job_logs/get_job_logs.js";
import { SubmitJobResponse } from "../infrastructure/http_submit_job.js";
import { GetJobResourcesResponse } from "../infrastructure/http_get_job_resources.js";
import { GetJobLogsResponse } from "../infrastructure/http_get_job_logs.js";
import { StopJobResponse } from "../infrastructure/http_stop_job.js";
import { GetJobsResponse } from "../infrastructure/http_get_jobs.js";
import { ControlPlane } from "../ports/control_plane.js";

export class API {
    constructor(
        private readonly submitJobService: SubmitJobService,
        private readonly getJobService: GetJobService,
        private readonly listJobsService: ListJobsService,
        private readonly stopJobService: StopJobService,
        private readonly getJobResourceService: GetJobResourceService,
        private readonly getJobLogsService: GetJobLogsService,
        private readonly controlPlane: ControlPlane
    ) {}

    async submitJob(job: Job): Promise<SubmitJobResponse> {
        return this.submitJobService.submit(job);
    }

    async getJob(jobId: string): Promise<Job> {
        return this.getJobService.get(jobId);
    }

    async listJobs(): Promise<GetJobsResponse> {
        return this.listJobsService.list();
    }

    async stopJob(jobId: string): Promise<StopJobResponse> {
        return this.stopJobService.stop(jobId);
    }

    async getJobResource(jobId: string): Promise<GetJobResourcesResponse> {
        return this.getJobResourceService.getResource(jobId);
    }

    async getJobLogs(jobId: string): Promise<GetJobLogsResponse> {
        return this.getJobLogsService.getLogs(jobId);
    }

    async reset(): Promise<void> {
        await this.controlPlane.reset();
    }

}