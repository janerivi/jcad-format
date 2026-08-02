import type { JcadDocument, JsonValue } from "./types.js";
import { assertValidJcad, JcadError, type JcadValidationIssue, type JcadValidationOptions } from "./validation.js";

export interface JcadEncodeOptions extends JcadValidationOptions {
  indent?: number;
  trailingNewline?: boolean;
}

const TOP_LEVEL_KEYS = [
  "$schema",
  "format",
  "version",
  "id",
  "name",
  "description",
  "metadata",
  "units",
  "material",
  "parameters",
  "sketches",
  "features",
  "extensions",
] as const;

export function parseJcadJson(source: string, options: JcadValidationOptions = {}): JcadDocument {
  let value: unknown;
  try {
    value = JSON.parse(source);
  } catch (cause) {
    const issue: JcadValidationIssue = {
      stage: "syntax",
      code: "invalid_json",
      path: "/",
      message: cause instanceof Error ? cause.message : "Invalid JSON.",
    };
    throw new JcadError("Unable to parse JCAD JSON.", [issue], { cause });
  }
  return assertValidJcad(value, options);
}

export function decodeJcad(input: string | Uint8Array, options: JcadValidationOptions = {}): JcadDocument {
  if (typeof input === "string") return parseJcadJson(input, options);
  try {
    return parseJcadJson(new TextDecoder("utf-8", { fatal: true }).decode(input), options);
  } catch (cause) {
    if (cause instanceof JcadError) throw cause;
    const issue: JcadValidationIssue = {
      stage: "syntax",
      code: "invalid_utf8",
      path: "/",
      message: cause instanceof Error ? cause.message : "Input is not valid UTF-8.",
    };
    throw new JcadError("Unable to decode JCAD bytes.", [issue], { cause });
  }
}

export function encodeJcad(document: JcadDocument, options: JcadEncodeOptions = {}): string {
  assertValidJcad(document, options);
  assertJsonData(document);
  const ordered = orderValue(document, true);
  const indent = options.indent ?? 2;
  if (!Number.isInteger(indent) || indent < 0 || indent > 10) {
    throw encodingError("indent must be an integer from 0 through 10.");
  }
  const encoded = JSON.stringify(ordered, null, indent);
  return encoded + (options.trailingNewline === false ? "" : "\n");
}

export function canonicalizeJcad(document: JcadDocument, options: JcadValidationOptions = {}): string {
  assertValidJcad(document, options);
  assertJsonData(document);
  return JSON.stringify(sortValue(document));
}

function orderValue(value: JsonValue | JcadDocument, topLevel = false): JsonValue {
  if (value === null || typeof value !== "object") return value;
  if (Array.isArray(value)) return value.map((item) => orderValue(item));

  const entries = Object.entries(value);
  entries.sort(([a], [b]) => {
    if (topLevel) {
      const aIndex = TOP_LEVEL_KEYS.indexOf(a as (typeof TOP_LEVEL_KEYS)[number]);
      const bIndex = TOP_LEVEL_KEYS.indexOf(b as (typeof TOP_LEVEL_KEYS)[number]);
      if (aIndex !== -1 || bIndex !== -1) {
        if (aIndex === -1) return 1;
        if (bIndex === -1) return -1;
        return aIndex - bIndex;
      }
    }
    return a.localeCompare(b);
  });
  return Object.fromEntries(entries.map(([key, item]) => [key, orderValue(item as JsonValue)]));
}

function sortValue(value: JsonValue | JcadDocument): JsonValue {
  if (value === null || typeof value !== "object") return value;
  if (Array.isArray(value)) return value.map(sortValue);
  return Object.fromEntries(
    Object.entries(value)
      .sort(([a], [b]) => a.localeCompare(b))
      .map(([key, item]) => [key, sortValue(item as JsonValue)]),
  );
}

function assertJsonData(value: unknown, path = "/", seen = new Set<object>()): void {
  if (value === null || typeof value === "string" || typeof value === "boolean") return;
  if (typeof value === "number") {
    if (Number.isFinite(value)) return;
    throw encodingError(`Non-finite number at ${path}.`);
  }
  if (typeof value !== "object") throw encodingError(`Non-JSON value at ${path}.`);
  if (seen.has(value)) throw encodingError(`Cyclic object at ${path}.`);
  seen.add(value);
  if (Array.isArray(value)) {
    value.forEach((item, index) => assertJsonData(item, `${path}/${index}`, seen));
  } else {
    for (const [key, item] of Object.entries(value)) {
      assertJsonData(item, `${path}/${escapePointer(key)}`, seen);
    }
  }
  seen.delete(value);
}

function encodingError(message: string): JcadError {
  return new JcadError("Unable to encode JCAD document.", [{ stage: "encoding", code: "invalid_json_value", path: "/", message }]);
}

function escapePointer(value: string): string {
  return value.replaceAll("~", "~0").replaceAll("/", "~1");
}
