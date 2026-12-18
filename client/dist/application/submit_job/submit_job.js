export class SubmitJobService {
    controlPlane;
    fileReader;
    constructor(controlPlane, fileReader) {
        this.controlPlane = controlPlane;
        this.fileReader = fileReader;
    }
    async submit(job) {
        // read the file
        let file = await this.fileReader.readFile(job.app.codePath);
        return this.controlPlane.submitJob(job, file);
    }
}
