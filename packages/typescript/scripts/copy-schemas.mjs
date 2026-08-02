import { copyFile, mkdir } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const packageRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const repositoryRoot = path.resolve(packageRoot, "../..");
const outputDirectory = path.join(packageRoot, "schema");
const names = ["jcad-part-v0.1.schema.json", "jcad-sketch-v0.schema.json"];

await mkdir(outputDirectory, { recursive: true });
for (const name of names) {
  await copyFile(path.join(repositoryRoot, "schema", name), path.join(outputDirectory, name));
}
