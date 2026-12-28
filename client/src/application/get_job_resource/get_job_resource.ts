import { Resource } from "../../domain/resource/resource.js";
import { ControlPlane } from "../../ports/control_plane.js";

export class GetJobResourceService {
    constructor(private readonly controlPlane: ControlPlane) {}

    async getResource(jobId: string): Promise<Resource> {
        if (!jobId) {
            throw new Error("Job ID is required");
        }

        return this.controlPlane.getJobResource(jobId);
    }
}