export class ListJobsService {
    controlPlane;
    constructor(controlPlane) {
        this.controlPlane = controlPlane;
    }
    async list() {
        return this.controlPlane.listJobs();
    }
}
