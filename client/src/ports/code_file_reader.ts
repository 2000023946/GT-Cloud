import { CodeFile } from "../domain/code_file/code_file.js";

export interface CodeFileReader {
    readFile(path: string): Promise<CodeFile>;
}