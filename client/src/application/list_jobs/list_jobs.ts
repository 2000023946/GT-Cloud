import { Job } from "../../domain/job/job.js";
import { ControlPlane } from "../../ports/control_plane.js";

export class ListJobsService {
    constructor(private readonly controlPlane: ControlPlane) {}

    async list(): Promise<Job[]> {
        return this.controlPlane.listJobs();
    }
}