import { Job } from "../../domain/job/job.js";
import { GetJobsResponse } from "../../infrastructure/http_get_jobs.js";
import { ControlPlane } from "../../ports/control_plane.js";

export class ListJobsService {
    constructor(private readonly controlPlane: ControlPlane) {}

    async list(): Promise<GetJobsResponse> {
        return this.controlPlane.listJobs();
    }
}