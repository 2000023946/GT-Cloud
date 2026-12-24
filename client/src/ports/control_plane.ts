import { CodeFile } from "../domain/code_file/code_file.js";
import { Job } from "../domain/job/job.js";
import { Resource } from "../domain/resource/resource.js";

export interface ControlPlane {
    submitJob(job: Job, file: CodeFile): Promise<Job>;
    getJob(jobId: string): Promise<Job>;
    listJobs(): Promise<Job[]>;
    stopJob(jobId: string): Promise<void>;

    //New methods
    getJobResource(jobId: string): Promise<Resource>;
    getJobLogs(jobId: string): Promise<string[]>;
}