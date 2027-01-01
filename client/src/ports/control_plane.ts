import { CodeFile } from "../domain/code_file/code_file.js";
import { Job } from "../domain/job/job.js";
import { Resource } from "../domain/resource/resource.js";
import { GetJobLogsResponse } from "../infrastructure/http_get_job_logs.js";
import { GetJobResourcesResponse } from "../infrastructure/http_get_job_resources.js";
import { GetJobsResponse } from "../infrastructure/http_get_jobs.js";
import { StopJobResponse } from "../infrastructure/http_stop_job.js";
import { SubmitJobResponse } from "../infrastructure/http_submit_job.js";

export interface ControlPlane {
    submitJob(job: Job, file: CodeFile): Promise<SubmitJobResponse>;
    getJob(jobId: string): Promise<Job>;
    listJobs(): Promise<GetJobsResponse>;
    stopJob(jobId: string): Promise<StopJobResponse>;

    //New methods
    getJobResource(jobId: string): Promise<GetJobResourcesResponse>;
    getJobLogs(jobId: string): Promise<GetJobLogsResponse>;
    reset(): Promise<void>;
}