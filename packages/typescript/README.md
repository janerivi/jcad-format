# `@janerivi/jcad-format`

Typed parsing, Draft 2020-12 schema validation, reference checking, and deterministic
JSON encoding for JCAD part `0.1` with embedded sketch `v0`. Package `0.3` adds
canonical `region_set` profiles, exact curve-use provenance, and truthful multi-body results.

> Status: prerelease source package. It is structured for a future public npm release
> but has not been published. Pin exact versions while the format is experimental.

## Install from a checkout

```bash
npm install
npm run build --workspace @janerivi/jcad-format
```

Expected result: ESM JavaScript and declarations are emitted to `dist/`, and the two
authoritative repository schemas are copied into the package staging directory.

## Parse and encode

```ts
import {
  canonicalizeJcad,
  decodeJcad,
  encodeJcad,
  type JcadDocument,
} from "@janerivi/jcad-format";

const document: JcadDocument = decodeJcad(inputBytes);
const reviewableJson = encodeJcad(document);
const contentKey = canonicalizeJcad(document);
```

`decodeJcad` accepts a string or `Uint8Array`, requires valid UTF-8/JSON, validates
both schemas, and runs reference checks by default. `encodeJcad` validates first,
preserves array order, emits stable object-key order, uses two spaces, and appends one
newline. `canonicalizeJcad` recursively sorts object keys and emits compact JSON; it
is deterministic for this TypeScript package, not RFC 8785 or a cross-language
hashing format.

## Validation layers

```ts
import {
  assertValidJcad,
  validateJcadReferences,
  validateJcadSchema,
} from "@janerivi/jcad-format";

const shape = validateJcadSchema(untrustedValue);
const document = assertValidJcad(untrustedValue, { references: false });
const references = validateJcadReferences(document);
```

Failures contain `stage`, `code`, JSON Pointer `path`, and `message`. `JcadError`
collects all available issues. Use `{ references: false }` only when intentionally
separating structural validation from cross-object reference validation.

## Current limits

- Reference checks cover stable-id uniqueness, typed sketch references, parameters,
  profiles, prior-feature dependencies, body availability, face planes, topology
  lineage/adjacency, and edge selections.
- Region-set profiles select either all current bounded regions or a non-empty explicit
  set. Explicit wires retain line/circle/arc entity ids, orientation, and optional exact
  source domains; display polygons and kernel handles are never persisted.
- The package does not evaluate expressions, solve constraints, prove loop closure,
  verify plane-frame orthonormality, or execute CAD geometry.
- It does not impose application-specific input size or compute-time limits.
- Schema validation is the format guarantee. Reference validation is this library's
  current implementation behavior and may gain additional diagnostics before 1.0.

Run `npm test --workspace @janerivi/jcad-format`. The tests decode and round-trip every
canonical example and exercise syntax, schema, and reference failures.

Code is MIT licensed. This README and the repository schemas/examples are CC0-1.0.
