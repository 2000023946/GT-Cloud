export class HttpClean {
    private readonly baseUrl: string;

    constructor(
        baseUrl: string = process.env.GTCLOUD_API_URL || "http://localhost:8080"
    ) {
        this.baseUrl = baseUrl;
    }

    async clean(): Promise<void> {
        const url = `${this.baseUrl}/jobs/clean`;

        const response = await fetch(url, {
            method: "DELETE",
        });

        if (!response.ok) {
            const responseBody = await response.text();

            throw new Error(
                `Clean failed: HTTP ${response.status} - ${responseBody || response.statusText}`
            );
        }
    }
}