import fs from "node:fs/promises";
import path from "node:path";
export class LocalCodeFileReader {
    async readFile(filePath) {
        const content = await fs.readFile(filePath);
        return {
            name: path.basename(filePath),
            content: new Uint8Array(content),
        };
    }
}
