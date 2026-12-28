import { Job } from "../domain/job/job.js";
import { Resource } from "../domain/resource/resource.js";
import { GetJobService } from "../application/get_job/get_job.js";
import { ListJobsService } from "../application/list_jobs/list_jobs.js";
import { StopJobService } from "../application/stop_job/stop_job.js";
import { SubmitJobService } from "../application/submit_job/submit_job.js";
import { GetJobResourceService } from "../application/get_job_resource/get_job_resource.js";
import { GetJobLogsService } from "../application/get_job_logs/get_job_logs.js";

export class API {
    constructor(
        private readonly submitJobService: SubmitJobService,
        private readonly getJobService: GetJobService,
        private readonly listJobsService: ListJobsService,
        private readonly stopJobService: StopJobService,
        private readonly getJobResourceService: GetJobResourceService,
        private readonly getJobLogsService: GetJobLogsService,
    ) {}

    async submitJob(job: Job): Promise<Job> {
        console.log("API: SubmitJob");
        return this.submitJobService.submit(job);
    }

    async getJob(jobId: string): Promise<Job> {
        console.log("API: GetJob");
        return this.getJobService.get(jobId);
    }

    async listJobs(): Promise<Job[]> {
        console.log("API: ListJobs");
        return this.listJobsService.list();
    }

    async stopJob(jobId: string): Promise<void> {
        console.log("API: StopJob");
        return this.stopJobService.stop(jobId);
    }

    async getJobResource(jobId: string): Promise<Resource> {
        console.log("API: GetJobResource");
        return this.getJobResourceService.getResource(jobId);
    }

    async getJobLogs(jobId: string): Promise<string[]> {
        console.log("API: GetJobLogs");
        return this.getJobLogsService.getLogs(jobId);
    }


}