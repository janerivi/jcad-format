# JCAD Conformance

Conformance is evidence for a specific JCAD version and implementation commit. It
does not imply that a CAD kernel can execute every valid feature.

The checked-in example set is defined once in
[`../examples/parts/conformance-corpus.json`](../examples/parts/conformance-corpus.json).
Schema validation and both helper suites fail when the manifest and directory drift.

## Evidence Levels

| Level | Required evidence |
| --- | --- |
| Syntax | Reject malformed UTF-8/JSON and accept valid JSON input |
| Schema | Validate every canonical example against both registered Draft 2020-12 schemas and reject representative invalid shapes |
| References | Detect duplicate ids, wrong reference types, missing parameters/profiles/features/bodies/topology, and invalid feature order where required |
| Preserving reader/writer | Parse, write, reparse, preserve ordered arrays and supported extensions, and retain analytical meaning |
| Reconstruction | Resolve dimensions, solve supported sketches, replay supported features in order, and report unsupported/failed operations explicitly |

An implementation may publish a lower evidence level. It must not claim full JCAD
conformance based only on JSON parsing or schema acceptance.

## Reference Commands

```bash
npm ci
npm test
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Expected result: every checked-in example validates and round-trips, malformed and
reference-invalid fixtures fail, documentation links resolve, and both helper suites
pass.

## Publishing Results

A useful conformance report identifies:

- implementation name, version, and exact commit;
- JCAD part and embedded-sketch versions;
- corpus commit and fixture list;
- evidence levels attempted and passed;
- commands, platform/toolchain versions, and results;
- known unsupported features and resource limits;
- whether writing preserves unknown namespaced extensions;
- whether deterministic output is implementation-local or cross-language.

Independent implementations should consume the same pinned corpus without importing
private behavior from either reference helper. Differences should become minimized
fixtures and explicit schema/spec decisions.
