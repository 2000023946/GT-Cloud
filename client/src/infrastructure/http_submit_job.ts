
import { Job } from "../domain/job/job.js";
import { CodeFile } from "../domain/code_file/code_file.js";

export class HttpSubmitJob {
    private readonly baseUrl: string;

    constructor(
        baseUrl: string = process.env.GTCLOUD_API_URL || "http://localhost:8080"
    ) {
        this.baseUrl = baseUrl;
    }

    async submitJob(job: Job, file: CodeFile): Promise<Job> {
        console.log("\n========== HTTP SUBMIT JOB ==========");

        const url = `${this.baseUrl}/jobs`;

        console.log("[HttpSubmitJob] URL:", url);
        console.log("[HttpSubmitJob] Method: POST");

        console.log("\n[HttpSubmitJob] Job information:");
        console.log("Job ID:", job.id);
        console.log("App ID:", job.app.id);
        console.log("Command:", job.app.command);
        console.log("CPU:", job.resources.cpu);
        console.log("Memory:", job.resources.memory);

        console.log("\n[HttpSubmitJob] Code file information:");
        console.log("Filename:", file.name);
        console.log("Content type:", file.content.constructor.name);
        console.log("Byte length:", file.content.length);

        const formData = new FormData();

        // Add metadata as individual multipart fields.
        formData.append("name", job.app.id);
        formData.append("start_command", job.app.command);
        formData.append("cpu_resource", String(job.resources.cpu));
        formData.append("memory_resource", String(job.resources.memory));

        // Upload the code file.
        formData.append(
            "code_file",
            new Blob([Uint8Array.from(file.content).buffer]),
            file.name
        );

        console.log("\n[HttpSubmitJob] Multipart request:");
        console.log("[HttpSubmitJob] Name:", job.app.id);
        console.log("[HttpSubmitJob] Start command:", job.app.command);
        console.log("[HttpSubmitJob] CPU:", job.resources.cpu);
        console.log("[HttpSubmitJob] Memory:", job.resources.memory);
        console.log("[HttpSubmitJob] Code file:", file.name);
        console.log("[HttpSubmitJob] Code bytes:", file.content.length);

        console.log("\n[HttpSubmitJob] Sending request...");

        const response = await fetch(url, {
            method: "POST",
            body: formData,
        });

        console.log("\n[HttpSubmitJob] Response received:");
        console.log("Status:", response.status);
        console.log("Status text:", response.statusText);
        console.log(
            "Headers:",
            Object.fromEntries(response.headers.entries())
        );

        const responseBody = await response.text();

        console.log("\n[HttpSubmitJob] Response body:");
        console.log(responseBody || "(empty response body)");

        console.log("=====================================\n");

        if (!response.ok) {
            throw new Error(
                `Failed to submit job (${response.status}): ${
                    responseBody || response.statusText
                }`
            );
        }

        return JSON.parse(responseBody) as Job;
    }
}
