#!/usr/bin/env node

import { readFile, readdir } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";
import Ajv2020 from "ajv/dist/2020.js";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const sketchSchema = await readJson("schema/jcad-sketch-v0.schema.json");
const partSchema = await readJson("schema/jcad-part-v0.1.schema.json");
const ajv = new Ajv2020({
  allErrors: true,
  strict: true,
  strictRequired: false,
  strictTypes: false,
});

ajv.addSchema(sketchSchema, sketchSchema.$id);
const validate = ajv.compile(partSchema);
const examplesDir = path.join(root, "examples/parts");
const examples = (await readdir(examplesDir))
  .filter((name) => name.endsWith(".jcad"))
  .sort();
const failures = [];

for (const name of examples) {
  const document = await readJson(path.join("examples/parts", name));
  if (!validate(document)) {
    failures.push(`${name}: ${ajv.errorsText(validate.errors, { separator: "; " })}`);
  }
}

if (failures.length > 0) {
  console.error(failures.join("\n"));
  process.exitCode = 1;
} else {
  console.log(`Validated ${examples.length} JCAD examples against JCAD part 0.1 and sketch v0.`);
}

async function readJson(relativePath) {
  return JSON.parse(await readFile(path.resolve(root, relativePath), "utf8"));
}
