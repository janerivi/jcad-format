# 8. Reference Helper Libraries

**Audience:** TypeScript and Rust SDK, importer, exporter, and service implementers.
**Goal:** adopt the repository helpers without confusing library behavior with the
normative schemas. **Prerequisite:** [compatibility and limitations](07-compatibility-and-limitations.md).

**Component versions:** JCAD part `0.1`, sketch `v0`, npm package
`@janerivi/jcad-format@0.1.0`, and Rust crate `jcad-format@0.1.0`. Both helpers are
M1 release candidates. Their archives, exported surfaces, licenses, notices, SBOMs,
and hashes are frozen by the ProsperCad Master Phase 7 release lane before publication.

```mermaid
flowchart TD
  B["UTF-8 JCAD bytes"] --> TS["TypeScript decodeJcad"]
  B --> RS["Rust from_slice"]
  TS --> S1["Draft 2020-12 schemas"]
  TS --> R1["Reference checks"]
  RS --> T1["Closed Serde model"]
  RS --> R2["Reference checks"]
  S1 --> D1["Typed document"]
  R1 --> D1
  T1 --> D2["Typed document"]
  R2 --> D2
  D1 --> E1["Deterministic JSON"]
  D2 --> E2["Deterministic JSON"]
```

## TypeScript package

The [TypeScript package](../../packages/typescript/) is ESM-only and shaped for a
future public npm release. It bundles generated copies of both authoritative schemas
at build/pack time and exports the typed document model.

```ts
import { decodeJcad, encodeJcad } from "@janerivi/jcad-format";

const source = new TextEncoder().encode(input);
const document = decodeJcad(source);
const output = encodeJcad(document);
```

`decodeJcad` rejects invalid UTF-8, JSON, schema shape, and cross-object references.
Use `validateJcadSchema` when only schema evidence is wanted, then
`validateJcadReferences` after narrowing to `JcadDocument`. `JcadError.issues`
contains `stage`, `code`, JSON Pointer `path`, `message`, and optional related ids.

```bash
npm run build --workspace @janerivi/jcad-format
npm test --workspace @janerivi/jcad-format
npm pack --dry-run --workspace @janerivi/jcad-format
```

Expected result: declarations and ESM output compile, six tests pass, and the package
preview contains `dist/`, `schema/`, README, license, and package metadata. Failures
usually mean schema/type drift, an invalid canonical fixture, or missing package files.

## Rust crate

The [Rust crate](../../crates/jcad-format/) exposes Serde models plus `from_str`,
`from_slice`, `to_string`, `to_vec`, `to_canonical_string`, and `validate`.

```rust
use jcad_format::{from_slice, to_vec};

let document = from_slice(input)?;
let output = to_vec(&document)?;
```

```bash
cargo fmt --all -- --check
cargo test --workspace --locked
```

Expected result: formatting passes and five integration tests decode and round-trip
the canonical fixtures while negative fixtures fail. A Serde decoding error indicates
syntax or typed-shape failure; `Error::Validation` carries reference issues.

## Deterministic output

Both encoders preserve array order, emit finite JSON numbers, and validate before
writing. Reviewable output uses stable object ordering, two-space indentation, and a
final newline. Canonical output recursively sorts object keys and uses compact JSON.
Each output is deterministic within its helper library, but the two serializers can
spell equivalent numbers differently (`1` versus `1.0`). Do not use these helpers'
compact output as a cross-language content hash. Adopt and test an explicit standard
such as RFC 8785 when interoperable hashes are required.

## Guarantees and limits

The schemas are the format guarantee. The helper APIs, diagnostics, and semantic
checks are implementation behavior. In particular:

- TypeScript uses the authoritative Draft 2020-12 schemas at runtime.
- Rust's closed tagged Serde model tracks v0.1 but is not itself a JSON Schema engine;
  include the root `npm run validate:examples` command in conformance evidence.
- Neither helper evaluates expressions, solves constraints, proves profile closure,
  validates exact geometry, checks frame orthonormality, or rebuilds a body.
- Consumers must add input-size, expression-complexity, solver, and geometry limits.

Next, run the [conformance checklist](09-conformance-checklist.md) against the helper
and the CAD implementation that consumes it.

[Previous: Compatibility and limitations](07-compatibility-and-limitations.md) | [Next: Conformance checklist](09-conformance-checklist.md)
