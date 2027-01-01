

import fs from "node:fs";
import process from "node:process";
import { start } from "../bootstrap/bootstrap.js";
import path from "node:path";
import { SubmitJobResponse } from "../infrastructure/http_submit_job.js";

async function main() {
    const args = process.argv.slice(2);
    const command = args[0];

    if (!command) {
        console.log("Usage: gtcloud <command> [options]");
        console.log("Commands: list, get <job-id>, stop <job-id>, submit <file>, resources <job-id>, logs <job-id>");
        process.exit(1);
    }

    const api = start();

    switch (command) {
        case "clean": {
            try {
                await api.reset();  
                console.log("\n========== CLEAN SUCCESS ==========\n");
                console.log("Status: SUCCESS");
                console.log("Message: Clean operation completed successfully.");
                console.log("\n==================================\n");
            } catch (error) {
                const errorMessage = error instanceof Error
                    ? error.message
                    : String(error);

                console.error("\n========== CLEAN FAILED ==========\n");
                console.error("Status: FAILED");
                console.error("Message: Clean operation failed.");
                console.error("\n==================================\n");
            }

        }
        case "list": {
            try {
                const result = await api.listJobs();

                console.log("\n========== LIST JOBS SUCCESS ==========\n");
                console.log(`HTTP Status: ${result.StatusCode}`);
                console.log("Status: SUCCESS");
                console.log("Error: NO");
                console.log("Error Type: NONE");

                if (result.Jobs.length === 0) {
                    console.log("Message: No jobs found.");
                } else {
                    console.log("Message: Jobs retrieved successfully.");
                    console.table(
                        result.Jobs.map((job) => ({
                            id: job.JobId,
                        }))
                    );
                }

                console.log("\n=======================================\n");

            } catch (error) {
                const errorMessage = error instanceof Error
                    ? error.message
                    : String(error);

                console.error("\n========== LIST JOBS FAILED ==========\n");

                try {
                    const response = JSON.parse(errorMessage);

                    console.error(`HTTP Status: ${response.StatusCode ?? 0}`);
                    console.error("Status: FAILED");
                    console.error("Error: YES");
                    console.error(`Error Type: ${response.ErrorType || "UNKNOWN"}`);
                    console.error(`Message: ${response.Message || errorMessage}`);

                } catch {
                    console.error("HTTP Status: 0");
                    console.error("Status: FAILED");
                    console.error("Error: YES");
                    console.error("Error Type: UNKNOWN");
                    console.error(`Message: ${errorMessage}`);
                }

                console.error("\n======================================\n");
                process.exitCode = 1;
            }

            break;
        }

        case "get": {
            const jobId = args[1];

            break;
        }

        case "stop": {
            const jobId = args[1];

            try {
                const result = await api.stopJob(jobId);

                if (result.IsError || !result.IsSuccess) {
                    throw new Error(JSON.stringify(result));
                }

                console.log("\n========== STOP JOB SUCCESS ==========\n");
                console.log(`Job ID: ${jobId}`);
                console.log(`HTTP Status: ${result.StatusCode}`);
                console.log("Status: SUCCESS");
                console.log("Error: NO");
                console.log(`Error Type: ${result.ErrorType || "NONE"}`);
                console.log(`Message: ${result.Message || "Job stopped successfully."}`);
                console.log("\n======================================\n");

            } catch (error) {
                const errorMessage = error instanceof Error
                    ? error.message
                    : String(error);

                console.error("\n========== STOP JOB FAILED ==========\n");
                console.error(`Job ID: ${jobId}`);

                try {
                    const response = JSON.parse(errorMessage);

                    console.error(`HTTP Status: ${response.StatusCode ?? 0}`);
                    console.error("Status: FAILED");
                    console.error("Error: YES");
                    console.error(`Error Type: ${response.ErrorType || "UNKNOWN"}`);
                    console.error(`Message: ${response.Message || "Unable to stop job."}`);

                } catch {
                    console.error("HTTP Status: 0");
                    console.error("Status: FAILED");
                    console.error("Error: YES");
                    console.error("Error Type: UNKNOWN");
                    console.error(`Message: ${errorMessage}`);
                }

                console.error("\n======================================\n");
                process.exitCode = 1;
            }

            break;
        }
        case "submit": {
            const filePath = args[1];

            try {
                const absoluteManifestPath = path.resolve(filePath);
                const manifestDirectory = path.dirname(absoluteManifestPath);

                const rawData = fs.readFileSync(absoluteManifestPath, "utf-8");
                const jobSpec = JSON.parse(rawData);

                jobSpec.app.codePath = path.resolve(
                    manifestDirectory,
                    jobSpec.app.codePath
                );

                const createdJob = await api.submitJob(jobSpec) as SubmitJobResponse;

                if (createdJob.IsError) {
                    console.error("\n========== SUBMIT JOB FAILED ==========\n");
                    console.error(`HTTP Status: ${createdJob.StatusCode}`);
                    console.error("Status: FAILED");
                    console.error("Error: YES");
                    console.error(`Error Type: ${createdJob.ErrorType}`);
                    console.error(`Message: ${createdJob.Message}`);
                    console.error("\n=======================================\n");

                    process.exitCode = 1;
                    break;
                }

                console.log("\n========== SUBMIT JOB SUCCESS ==========\n");
                console.log(`HTTP Status: ${createdJob.StatusCode}`);
                console.log("Status: SUCCESS");
                console.log(`Message: ${createdJob.Message}`);
                console.log("Error: NO");
                console.log(`Error Type: ${createdJob.ErrorType || "NONE"}`);
                console.log("\n========================================\n");

            } catch (error) {
                const errorMessage = error instanceof Error
                    ? error.message
                    : String(error);

                console.error("\n========== SUBMIT JOB FAILED ==========\n");
                console.error("HTTP Status: 0");
                console.error("Status: FAILED");
                console.error("Error: YES");
                console.error("Error Type: UNKNOWN");
                console.error(`Message: ${errorMessage}`);
                console.error("\n=======================================\n");

                process.exitCode = 1;
            }

            break;
        }

        case "resources": {
            const jobId = args[1];

            try {
                const resources = await api.getJobResource(jobId);

                if (resources.IsError) {
                    throw new Error(JSON.stringify(resources));
                }

                console.log("\n========== JOB RESOURCES SUCCESS ==========\n");
                console.log(`Job ID: ${jobId}`);
                console.log(`HTTP Status: ${resources.StatusCode}`);
                console.log("Status: SUCCESS");
                console.log(`CPU Used: ${resources.CpuUsed}`);
                console.log(`Memory Used: ${resources.MemoryUsed}`);
                console.log(`Max CPU: ${resources.CpuMax}`);
                console.log(`Max Memory: ${resources.MemoryMax}`);
                console.log("Error: NO");
                console.log(`Error Type: ${resources.ErrorType || "NONE"}`);
                console.log("Message: Job resources retrieved successfully.");
                console.log("\n============================================\n");

            } catch (error) {
                const errorMessage = error instanceof Error
                    ? error.message
                    : String(error);

                console.error("\n========== GET JOB RESOURCES FAILED ==========\n");
                console.error(`Job ID: ${jobId}`);

                try {
                    const response = JSON.parse(errorMessage);

                    console.error(`HTTP Status: ${response.StatusCode ?? 0}`);
                    console.error("Status: FAILED");
                    console.error("Error: YES");
                    console.error(`Error Type: ${response.ErrorType || "UNKNOWN"}`);
                    console.error(`Message: ${response.Message || "Unable to retrieve job resources."}`);

                } catch {
                    console.error("HTTP Status: 0");
                    console.error("Status: FAILED");
                    console.error("Error: YES");
                    console.error("Error Type: UNKNOWN");
                    console.error(`Message: ${errorMessage}`);
                }

                console.error("\n===============================================\n");
                process.exitCode = 1;
            }

            break;
        }

        case "logs": {
            const jobId = args[1];

            try {
                const result = await api.getJobLogs(jobId);

                if (result.IsError) {
                    console.error("\n========== GET JOB LOGS FAILED ==========\n");
                    console.error(`Job ID: ${jobId}`);
                    console.error(`HTTP Status: ${result.StatusCode}`);
                    console.error("Status: FAILED");
                    console.error("Error: YES");
                    console.error(`Error Type: ${result.ErrorType || "UNKNOWN"}`);
                    console.error(`Message: ${result.Message || "Unable to retrieve job logs."}`);

                    if (result.Stdout) {
                        console.error(`Stdout:\n${result.Stdout}`);
                    }

                    if (result.Stderr) {
                        console.error(`Stderr:\n${result.Stderr}`);
                    }

                    console.error("\n=========================================\n");
                    process.exitCode = 1;
                    break;
                }

                console.log("\n========== GET JOB LOGS SUCCESS ==========\n");
                console.log(`Job ID: ${jobId}`);
                console.log(`HTTP Status: ${result.StatusCode}`);
                console.log("Status: SUCCESS");
                console.log("Error: NO");
                console.log(`Error Type: ${result.ErrorType || "NONE"}`);
                console.log(`Message: ${result.Message || "Job logs retrieved successfully."}`);

                console.log("\n---------- STDOUT ----------");
                console.log(result.Stdout || "No stdout available.");

                console.log("\n---------- STDERR ----------");
                console.log(result.Stderr || "No stderr available.");

                console.log("\n==========================================\n");

            } catch (error) {
                const errorMessage = error instanceof Error
                    ? error.message
                    : String(error);

                console.error("\n========== GET JOB LOGS FAILED ==========\n");
                console.error(`Job ID: ${jobId}`);

                const statusStart = errorMessage.lastIndexOf(" (");
                const statusEnd = errorMessage.indexOf("): ", statusStart);

                if (statusStart !== -1 && statusEnd !== -1) {
                    const responseBody = errorMessage.substring(statusEnd + 3);

                    try {
                        const response = JSON.parse(responseBody);

                        console.error(`HTTP Status: ${response.StatusCode ?? errorMessage.substring(statusStart + 2, statusEnd)}`);
                        console.error("Status: FAILED");
                        console.error("Error: YES");
                        console.error(`Error Type: ${response.ErrorType || "UNKNOWN"}`);
                        console.error(`Message: ${response.Message || "Unable to retrieve job logs."}`);

                        if (response.Stdout) {
                            console.error(`Stdout:\n${response.Stdout}`);
                        }

                        if (response.Stderr) {
                            console.error(`Stderr:\n${response.Stderr}`);
                        }

                    } catch {
                        console.error(`HTTP Status: ${errorMessage.substring(statusStart + 2, statusEnd)}`);
                        console.error("Status: FAILED");
                        console.error("Error: YES");
                        console.error("Error Type: UNKNOWN");
                        console.error(`Message: ${errorMessage}`);
                    }

                } else {
                    console.error("HTTP Status: 0");
                    console.error("Status: FAILED");
                    console.error("Error: YES");
                    console.error("Error Type: UNKNOWN");
                    console.error(`Message: ${errorMessage}`);
                }

                console.error("\n=========================================\n");
                process.exitCode = 1;
            }

            break;
        }

        default:
            console.error(`Unknown command: ${command}`);
            process.exit(1);
    }
}

main().catch((error) => {
    console.error("Error:", error instanceof Error ? error.message : String(error));
    process.exitCode = 1;
});
