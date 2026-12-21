export class HttpGetJobLogs {
    baseUrl;
    constructor(baseUrl = process.env.GTCLOUD_API_URL || "http://localhost:8080") {
        this.baseUrl = baseUrl;
    }
    async getJobLogs(jobId) {
        console.log("\n========== HTTP GET JOB LOGS ==========");
        const url = `${this.baseUrl}/jobs/${jobId}/logs`;
        console.log("[HttpGetJobLogs] URL:", url);
        console.log("[HttpGetJobLogs] Method: GET");
        const response = await fetch(url);
        const responseBody = await response.text();
        console.log("[HttpGetJobLogs] Status:", response.status);
        console.log("[HttpGetJobLogs] Response body:", responseBody);
        if (!response.ok) {
            throw new Error(`Failed to fetch logs for job ${jobId} (${response.status}): ${responseBody || response.statusText}`);
        }
        const result = JSON.parse(responseBody);
        if (result.IsError) {
            throw new Error(`Failed to retrieve logs for job ${jobId}: ${result.Message}`);
        }
        return result;
    }
}
