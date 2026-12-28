import { CodeFile } from "../src/domain/code_file/code_file.js";
import { CodeFileReader } from "../src/ports/code_file_reader.js";


export class MockCodeFileReader implements CodeFileReader {
    async readFile(filePath: string): Promise<CodeFile> {
        return {
            name: "mock-app.js",
            content: new TextEncoder().encode("console.log('Hello GT-Cloud');"),
        };
    }
}