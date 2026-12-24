
export class HttpStopJob {
    private readonly baseUrl: string;

    constructor(
        baseUrl: string = process.env.GTCLOUD_API_URL || "http://localhost:8080"
    ) {
        this.baseUrl = baseUrl;
    }

    async stopJob(jobId: string): Promise<void> {
        console.log("\n========== HTTP STOP JOB ==========");

        const url = `${this.baseUrl}/jobs/${encodeURIComponent(jobId)}`;

        console.log("[HttpStopJob] URL:", url);
        console.log("[HttpStopJob] Method: DELETE");
        console.log("[HttpStopJob] Job ID:", jobId);

        console.log("\n[HttpStopJob] Sending request...");

        const response = await fetch(url, {
            method: "DELETE",
        });

        console.log("\n[HttpStopJob] Response received:");
        console.log("Status:", response.status);
        console.log("Status text:", response.statusText);

        const responseBody = await response.text();

        console.log("\n[HttpStopJob] Response body:");
        console.log(responseBody || "(empty response body)");

        console.log("====================================\n");

        if (!response.ok) {
            throw new Error(
                `Failed to stop job (${response.status}): ${
                    responseBody || response.statusText
                }`
            );
        }
    }
}
