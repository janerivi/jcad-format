import { readFile, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const packageRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const repositoryRoot = path.resolve(packageRoot, "../..");
const part = await readJson("jcad-part-v0.1.schema.json");
const sketch = await readJson("jcad-sketch-v0.schema.json");
const output = `// Generated from the repository schemas by npm run generate. Do not edit.\n\nexport const JCAD_PART_SCHEMA = ${JSON.stringify(part, null, 2)} as const;\n\nexport const JCAD_SKETCH_SCHEMA = ${JSON.stringify(sketch, null, 2)} as const;\n`;

await writeFile(path.join(packageRoot, "src/generated-schemas.ts"), output, "utf8");

async function readJson(name) {
  return JSON.parse(await readFile(path.join(repositoryRoot, "schema", name), "utf8"));
}
