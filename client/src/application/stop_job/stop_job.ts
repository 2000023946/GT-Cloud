import { StopJobResponse } from "../../infrastructure/http_stop_job.js";
import { ControlPlane } from "../../ports/control_plane.js";

export class StopJobService {
    constructor(private readonly controlPlane: ControlPlane) {}

    async stop(jobId: string): Promise<StopJobResponse> {
        return this.controlPlane.stopJob(jobId);
    }
}