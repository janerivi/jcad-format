# Contributing To JCAD Format

JCAD changes must keep the schema, examples, helper libraries, and implementer
guidance synchronized. The schemas are the normative contract; helper behavior must
not silently redefine them.

## Before Starting

1. Read the [versioning policy](docs/VERSIONING.md),
   [extension policy](docs/EXTENSIONS.md), and
   [conformance model](docs/CONFORMANCE.md).
2. Search existing GitHub issues for the same format or interoperability question.
3. Pin the exact repository commit used for experiments and reports.

Do not use or translate incompatible CAD or solver source. Contributions must be
original or based on sources whose licenses permit inclusion under this repository's
CC0/MIT boundaries.

## Change Requirements

A schema-shape change normally requires all of the following in one reviewable
change:

- updated JSON Schema and an explicit format-version decision;
- at least one small conforming or intentionally invalid fixture;
- TypeScript types, validation, and tests;
- Rust models, validation, and tests;
- implementer-guide updates describing reconstruction and failure behavior;
- a `CHANGELOG.md` entry;
- compatibility and migration notes when existing documents or readers are affected.

Do not add application state, generated meshes, thumbnails, recovery data, or
runtime kernel handles to JCAD source.

## Verification

```bash
npm ci
npm test
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
npm pack --dry-run --workspace @janerivi/jcad-format
```

Expected result: schemas, every example, both helper implementations, documentation
links, formatting, lint, tests, and package contents pass.

## Pull Request Evidence

Describe the developer goal, schema and compatibility effect, commands run, expected
result, limitations, migration needs, and exact commit tested. Keep examples small
and deterministic. Do not include private URLs, credentials, proprietary models, or
third-party payloads without redistribution permission.

## Licensing

Schema, example, and format-documentation contributions are provided under CC0 1.0
Universal. Reference implementation and tooling contributions are provided under
MIT. By contributing, you confirm you have the right to provide the work under the
applicable repository license.
