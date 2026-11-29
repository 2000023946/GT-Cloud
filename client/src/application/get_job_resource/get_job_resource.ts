import { Resource } from "../../domain/resource/resource";
import { ControlPlane } from "../../ports/control_plane";

export class GetJobResourceService {
    constructor(private readonly controlPlane: ControlPlane) {}

    async getResource(jobId: string): Promise<Resource> {
        if (!jobId) {
            throw new Error("Job ID is required");
        }

        return this.controlPlane.getJobResource(jobId);
    }
}