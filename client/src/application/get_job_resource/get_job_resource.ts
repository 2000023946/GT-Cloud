import { Resource } from "../../domain/resource/resource.js";
import { GetJobResourcesResponse } from "../../infrastructure/http_get_job_resources.js";
import { ControlPlane } from "../../ports/control_plane.js";

export class GetJobResourceService {
    constructor(private readonly controlPlane: ControlPlane) {}

    async getResource(jobId: string): Promise<GetJobResourcesResponse> {
        if (!jobId) {
            throw new Error("Job ID is required");
        }

        return this.controlPlane.getJobResource(jobId);
    }
}