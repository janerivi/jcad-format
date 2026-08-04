# JCAD Format

JCAD is an open JSON format for editable, parametric CAD source. A `.jcad` file
contains the analytical information needed to reconstruct a model: units,
parameters, sketches, constraints, ordered features, body references, and semantic
topology.

JCAD deliberately excludes derived meshes, thumbnails, viewer state, recovery data,
and runtime geometry-kernel handles. Those artifacts can be regenerated from the
source document.

> Status: JCAD part format `0.1` and embedded sketch format `v0` are early,
> versioned specifications. Readers should reject unsupported versions explicitly.

The schemas are the normative format contract. Helper-library reference validation,
diagnostics, and deterministic encoding are implementation behavior unless a rule is
also expressed by the schema or a versioned specification document.

## Repository contents

- [`schema/jcad-part-v0.1.schema.json`](schema/jcad-part-v0.1.schema.json): JSON
  Schema Draft 2020-12 definition for JCAD part documents.
- [`schema/jcad-sketch-v0.schema.json`](schema/jcad-sketch-v0.schema.json): the
  embedded sketch-block schema referenced by JCAD v0.1. Its historical identifier
  is retained for format compatibility.
- [`examples/parts/`](examples/parts/): conforming source documents ranging from
  minimal sketches to the comprehensive multi-axis
  [`complex-part.jcad`](examples/parts/complex-part.jcad) example.
- [`examples/parts/conformance-corpus.json`](examples/parts/conformance-corpus.json):
  the authoritative example list consumed by schema, TypeScript, and Rust checks.
- [`docs/implementer-guide/`](docs/implementer-guide/): illustrated reader,
  writer, and model-reconstruction guidance.
- [`packages/typescript/`](packages/typescript/): typed parsing, validation, and
  deterministic encoding shaped as the future public `@janerivi/jcad-format`
  npm package.
- [`crates/jcad-format/`](crates/jcad-format/): typed Rust parsing, validation,
  and deterministic encoding shaped as the future `jcad-format` crate.
- [`scripts/validate-examples.mjs`](scripts/validate-examples.mjs): strict schema
  validation for all checked-in `.jcad` examples.

Project policy and participation:

- [`docs/VERSIONING.md`](docs/VERSIONING.md): format and helper compatibility policy.
- [`docs/EXTENSIONS.md`](docs/EXTENSIONS.md): extension naming and preservation.
- [`docs/CONFORMANCE.md`](docs/CONFORMANCE.md): implementation evidence levels.
- [`CONTRIBUTING.md`](CONTRIBUTING.md): schema, fixture, helper, and documentation changes.
- [`SECURITY.md`](SECURITY.md) and [`SUPPORT.md`](SUPPORT.md): safe reporting and support scope.
- [`CHANGELOG.md`](CHANGELOG.md): format and helper release history.

## Prerequisites

- Node.js 20 or newer and npm for schema validation and the TypeScript helper.
- Rust 1.85 or newer and Cargo for the Rust helper.

## Quick validation

```bash
npm ci
npm test
```

Expected result: every example validates against both registered schemas and all
TypeScript package tests, relative documentation links, and diagram files pass.

Run the Rust helper tests separately:

```bash
cargo test --workspace --locked
```

The helper packages are prerelease reference implementations. They are not published
to npm or crates.io yet.

## Design principles

1. Source is authoritative; generated geometry is replaceable.
2. Stable ids, not display names or tessellation indices, carry references.
3. Feature history is ordered and preserves modelling intent.
4. Unknown core fields are rejected; namespaced extensions can be preserved.
5. Readers distinguish schema conformance from their own execution capabilities.

See the [versioning policy](docs/VERSIONING.md) before depending on prerelease
behavior. Pin an exact Git commit or helper version while JCAD remains experimental.

Start with the [JCAD v0.1 Implementer Guide](docs/implementer-guide/README.md).

## Licensing

- Schemas, examples, and documentation are dedicated under **CC0 1.0 Universal**.
  See [`LICENSE-CC0`](LICENSE-CC0).
- Validation scripts and other reference code are licensed under **MIT**. See
  [`LICENSE`](LICENSE).

## Support

Use [GitHub Issues](https://github.com/janerivi/jcad-format/issues) for reproducible
format questions, conformance gaps, and documentation defects. Follow
[`SECURITY.md`](SECURITY.md) for potentially exploitable parser or resource-handling
problems.
