import { rm } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const packageRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

await Promise.all([
  rm(path.join(packageRoot, "dist"), { force: true, recursive: true }),
  rm(path.join(packageRoot, "schema"), { force: true, recursive: true }),
]);
