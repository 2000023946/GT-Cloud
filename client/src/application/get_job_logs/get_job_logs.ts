import { ControlPlane } from "../../ports/control_plane.js";

export class GetJobLogsService {
    constructor(private readonly controlPlane: ControlPlane) {}

    async getLogs(jobId: string): Promise<string[]> {
        if (!jobId) {
            throw new Error("Job ID is required");
        }
        return this.controlPlane.getJobLogs(jobId);
    }
}