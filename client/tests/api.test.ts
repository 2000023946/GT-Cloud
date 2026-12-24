import { describe, it, expect, beforeEach } from "vitest";
import { API } from "../src/api/api";
import { SubmitJobService } from "../src/application/submit_job/submit_job";
import { GetJobService } from "../src/application/get_job/get_job";
import { ListJobsService } from "../src/application/list_jobs/list_jobs";
import { StopJobService } from "../src/application/stop_job/stop_job";
import { GetJobResourceService } from "../src/application/get_job_resource/get_job_resource";
import { GetJobLogsService } from "../src/application/get_job_logs/get_job_logs";
import { MockControlPlane } from "./mock_control_plane";
import { Job } from "../src/domain/job/job";
import { MockCodeFileReader } from "./mock_code_file_reader";


describe("GT-Cloud Client MVP API", () => {
    let mockPlane: MockControlPlane;
    let api: API;
    let mockFileReader: MockCodeFileReader;
    const sampleJob = {
        id: "job-101",
        app: { name: "web-worker", image: "nginx:latest"} as any,
        status: "RUNNING" as any,
        resources: { cpu: 2, memory: 512} as any,
        networkRules: [],
    } as unknown as Job;

    beforeEach(() => {
        mockPlane = new MockControlPlane();
        mockFileReader = new MockCodeFileReader;
        api = new API(
            new SubmitJobService(mockPlane, mockFileReader),
            new GetJobService(mockPlane),
            new ListJobsService(mockPlane),
            new StopJobService(mockPlane),
            new GetJobResourceService(mockPlane),
            new GetJobLogsService(mockPlane),
        );
    });

    describe("Funcitonal Paths", () => {
        it("submits, gets, and lists jobs", async () => {
            const created = await api.submitJob(sampleJob);
            expect(created.id).toBe("job-101");

            const fetched = await api.getJob("job-101");
            expect(fetched.id).toBe("job-101");

            const allJobs = await api.listJobs();
            expect(allJobs).toHaveLength(1);
            expect(allJobs[0].id).toBe("job-101");
        });

        it ("retrieves job resources", async () => {
            await api.submitJob(sampleJob);
            
            const resources = await api.getJobResource("job-101");
            expect(resources).toEqual({ cpu: 2, memory: 512});
        });

        it("retrieves job logs", async () => {
            await api.submitJob(sampleJob);

            const logs = await api.getJobLogs("job-101");
            expect(logs[logs.length - 1]).toContain("submitted");
        });
    });

    describe("Failure & Validation Paths", () => {
        it("throws when querying a non-existent job", async () => {
            await expect(api.getJob("missing-id")).rejects.toThrow("Job not found");
            await expect(api.stopJob("missing-id")).rejects.toThrow("Job not found");
            await expect(api.getJobResource("missing-id")).rejects.toThrow("Resources not found");
            await expect(api.getJobLogs("missing-id")).rejects.toThrow("Logs not found");
        }); 

        it("validates empty job IDs in resource and log services", async () => {
            await expect(api.getJobResource("")).rejects.toThrow("Job ID is required");
            await expect(api.getJobLogs("")).rejects.toThrow("Job ID is required");
        });

        it("propagates Control Plane network failures", async () => {
            mockPlane.shouldFail = true;

            await expect(api.submitJob(sampleJob)).rejects.toThrow("Simulated Control Plane network failure");
            await expect(api.listJobs()).rejects.toThrow("Simulated Control Plane network failure");
            await expect(api.getJob("job-101")).rejects.toThrow("Simulated Control Plane network failure");
            await expect(api.stopJob("job-101")).rejects.toThrow("Simulated Control Plane network failure");
            await expect(api.getJobResource("job-101")).rejects.toThrow("Simulated Control Plane network failure");
            await expect(api.getJobLogs("job-101")).rejects.toThrow("Simulated Control Plane network failure");
        });
    });
});