export {
  canonicalizeJcad,
  decodeJcad,
  encodeJcad,
  parseJcadJson,
  type JcadEncodeOptions,
} from "./codec.js";
export {
  assertValidJcad,
  JcadError,
  validateJcad,
  validateJcadReferences,
  validateJcadSchema,
  type JcadValidationIssue,
  type JcadValidationOptions,
  type JcadValidationResult,
  type JcadValidationStage,
} from "./validation.js";
export * from "./types.js";

export const JCAD_FORMAT = "jcad" as const;
export const JCAD_VERSION = "0.1" as const;
export const JCAD_PART_MEDIA_TYPE = "application/vnd.prospercad.jcad+json" as const;
export const JCAD_PART_SCHEMA_ID = "https://schema.prospercad.dev/jcad-part/v0.1.json" as const;
export const JCAD_SKETCH_SCHEMA_ID = "https://schema.prospercad.dev/pcad-sketch/v0.json" as const;
