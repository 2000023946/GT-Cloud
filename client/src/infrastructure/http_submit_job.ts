import { Job } from "../domain/job/job.js";
import { CodeFile } from "../domain/code_file/code_file.js";

export interface SubmitJobResponse {
    StatusCode: number;
    IsError: boolean;
    Message: string;
    ErrorType: string;
}

export class HttpSubmitJob {
    private readonly baseUrl: string;

    constructor(
        baseUrl: string = process.env.GTCLOUD_API_URL || "http://localhost:8080"
    ) {
        this.baseUrl = baseUrl;
    }

    async submitJob(job: Job, file: CodeFile): Promise<SubmitJobResponse> {
        const url = `${this.baseUrl}/jobs`;

        const formData = new FormData();

        formData.append("name", job.app.id);
        formData.append("start_command", job.app.command);
        formData.append("cpu_resource", String(job.resources.cpu));
        formData.append("memory_resource", String(job.resources.memory));

        formData.append(
            "code_file",
            new Blob([Uint8Array.from(file.content).buffer]),
            file.name
        );

        const response = await fetch(url, {
            method: "POST",
            body: formData,
        });

        const responseBody = await response.text();

        let result: Partial<SubmitJobResponse>;

        try {
            result = JSON.parse(responseBody);
        } catch {
            return {
                StatusCode: response.status,
                IsError: true,
                Message: responseBody || response.statusText,
                ErrorType: "UNKNOWN",
            };
        }

        return {
            StatusCode: response.status,
            IsError: !response.ok || result.IsError === true,
            Message: result.Message || response.statusText,
            ErrorType: result.ErrorType || (response.ok ? "NONE" : "UNKNOWN"),
        };
    }
}