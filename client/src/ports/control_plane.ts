import { Job } from "../domain/job/job";
import { Resource } from "../domain/resource/resource";

export interface ControlPlane {
    submitJob(job: Job): Promise<Job>;
    getJob(jobId: string): Promise<Job>;
    listJobs(): Promise<Job[]>;
    stopJob(jobId: string): Promise<void>;

    //New methods
    getJobResource(jobId: string): Promise<Resource>;
    getJobLogs(jobId: string): Promise<string[]>;
}