import fs from "node:fs/promises";
import path from "node:path";
import { CodeFile } from "../domain/code_file/code_file.js";
import { CodeFileReader } from "../ports/code_file_reader.js";

export class LocalCodeFileReader implements CodeFileReader {
    async readFile(filePath: string): Promise<CodeFile> {
        const content = await fs.readFile(filePath);

        return {
            name: path.basename(filePath),
            content: new Uint8Array(content),
        };
    }
}