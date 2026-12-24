import { describe, it, expect, beforeEach } from "vitest";
import { API } from "../src/api/api";
import { Job } from "../src/domain/job/job";
import { JobStatus } from "../src/domain/job/job_status";
import { Resource } from "../src/domain/resource/resource";
import { ControlPlane } from "../src/ports/control_plane";

export class MockControlPlane implements ControlPlane {
    public jobs = new Map<string, Job>();
    public resources = new Map<string, Resource>();
    public logs = new Map<string, string[]>();
    public shouldFail = false;

    private checkFailure(): void {
        if (this.shouldFail) {
            throw new Error("Simulated Control Plane network failure");
        }
    }

    async submitJob(job: Job): Promise<Job> {
        this.checkFailure();
        this.jobs.set(job.id, job);
        this.resources.set(job.id, job.resources);
        this.logs.set(job.id, [`[INFO] Job ${job.id} submitted`]);
        return job;
    }

    async getJob(jobId: string): Promise<Job> {
        this.checkFailure();
        const job = this.jobs.get(jobId);
        if (!job) {
            throw new Error(`Job not found: ${jobId}`);
        }
        return job;
    }

    async listJobs(): Promise<Job[]> {
        this.checkFailure();
        return Array.from(this.jobs.values());
    }

    async stopJob(jobId: string): Promise<void> {
        this.checkFailure();
        const job = this.jobs.get(jobId);
        if (!job) {
            throw new Error(`Job not found: ${jobId}`);
        }
        job.status = JobStatus.CANCELLED;
        this.logs.get(jobId)?.push(`[INFO] Job ${jobId} stopped`);
    }

    async getJobResource(jobId: string): Promise<Resource> {
        this.checkFailure();
        const resource = this.resources.get(jobId);
        if (!resource) {
            throw new Error(`Resources not found for job: ${jobId}`);
        }
        return resource;
    }

    async getJobLogs(jobId: string): Promise<string[]> {
        this.checkFailure();
        const jobLogs = this.logs.get(jobId);
        if (!jobLogs) {
            throw new Error(`Logs not found for job: ${jobId}`);
        }
        return jobLogs;
    }
}
