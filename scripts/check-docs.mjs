#!/usr/bin/env node

import { existsSync } from "node:fs";
import { readdir, readFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const rootMarkdownFiles = (await readdir(root, { withFileTypes: true }))
  .filter((entry) => entry.isFile() && entry.name.endsWith(".md"))
  .map((entry) => path.join(root, entry.name));
const markdownFiles = [...rootMarkdownFiles, ...await findFiles(path.join(root, "docs"), ".md")].sort();
const failures = [];

for (const markdownFile of markdownFiles) {
  const source = await readFile(markdownFile, "utf8");
  for (const match of source.matchAll(/!?\[[^\]]*\]\(([^)]+)\)/g)) {
    const target = match[1].trim().replace(/^<|>$/g, "");
    if (/^(?:[a-z]+:|#)/i.test(target)) continue;
    const fileTarget = decodeURIComponent(target.split("#", 1)[0]);
    if (fileTarget && !existsSync(path.resolve(path.dirname(markdownFile), fileTarget))) {
      failures.push(`${relative(markdownFile)}: missing link target ${target}`);
    }
  }

  const mermaidStarts = source.match(/^```mermaid\s*$/gm)?.length ?? 0;
  const mermaidBlocks = source.match(/^```mermaid\s*$[\s\S]*?^```\s*$/gm)?.length ?? 0;
  if (mermaidStarts !== mermaidBlocks) failures.push(`${relative(markdownFile)}: unpaired Mermaid fence`);
  if (/\/Users\/|\.\.\/\.\.\/\.\.\/|localhost|127\.0\.0\.1/.test(source)) {
    failures.push(`${relative(markdownFile)}: contains a local-only path or URL`);
  }
}

for (const svgFile of await findFiles(path.join(root, "docs"), ".svg")) {
  const source = await readFile(svgFile, "utf8");
  if (!source.includes("<svg") || !source.includes("</svg>")) {
    failures.push(`${relative(svgFile)}: incomplete SVG wrapper`);
  }
}

if (failures.length > 0) {
  console.error(failures.map((failure) => `- ${failure}`).join("\n"));
  process.exitCode = 1;
} else {
  console.log(`Checked ${markdownFiles.length} Markdown files and all linked documentation assets.`);
}

async function findFiles(directory, extension) {
  const found = [];
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    const entryPath = path.join(directory, entry.name);
    if (entry.isDirectory()) found.push(...await findFiles(entryPath, extension));
    else if (entry.name.endsWith(extension)) found.push(entryPath);
  }
  return found.sort();
}

function relative(file) {
  return path.relative(root, file);
}
