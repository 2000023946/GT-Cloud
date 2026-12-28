import { Job } from "../../domain/job/job.js";
import { ControlPlane } from "../../ports/control_plane.js";

export class GetJobService {
    constructor(private readonly controlPlane: ControlPlane) {}

    async get(jobId: string): Promise<Job> {
        return this.controlPlane.getJob(jobId);
    }
}