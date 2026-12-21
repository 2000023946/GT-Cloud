export class HttpGetJobResources {
    baseUrl;
    constructor(baseUrl = process.env.GTCLOUD_API_URL || "http://localhost:8080") {
        this.baseUrl = baseUrl;
    }
    async getJobResources(jobId) {
        console.log("\n========== HTTP GET JOB RESOURCES ==========");
        const url = `${this.baseUrl}/jobs/${jobId}/resources`;
        console.log("[HttpGetJobResources] URL:", url);
        console.log("[HttpGetJobResources] Method: GET");
        const response = await fetch(url);
        const responseBody = await response.text();
        console.log("[HttpGetJobResources] Status:", response.status);
        console.log("[HttpGetJobResources] Response body:", responseBody);
        if (!response.ok) {
            throw new Error(`Failed to fetch resources for job ${jobId} (${response.status}): ${responseBody || response.statusText}`);
        }
        const result = JSON.parse(responseBody);
        if (result.IsError) {
            throw new Error(`Failed to retrieve resources for job ${jobId}: ${result.Message}`);
        }
        return result;
    }
}
