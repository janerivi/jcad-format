# `jcad-format`

Typed Serde models, reference validation, and deterministic JSON encoding for JCAD
part `0.1` with embedded sketch `v0`.

> Status: prerelease source crate. `publish = false` prevents an accidental crates.io
> release while the format is experimental.

Requires Rust 1.85 or newer.

## Use from this workspace

Run from the repository root:

```bash
cargo test --workspace --locked
```

For a neighboring source checkout, use a pinned path dependency:

```toml
[dependencies]
jcad-format = { path = "../jcad-format/crates/jcad-format" }
```

```rust
use jcad_format::{from_slice, to_canonical_string, to_vec, Document};

fn round_trip(input: &[u8]) -> Result<(Document, Vec<u8>, String), jcad_format::Error> {
    let document = from_slice(input)?;
    let pretty = to_vec(&document)?;
    let canonical = to_canonical_string(&document)?;
    Ok((document, pretty, canonical))
}
```

`from_str` and `from_slice` reject malformed JSON, unsupported tagged variants,
missing required fields, unknown fields in closed schema objects, and failed reference
checks. `to_string`/`to_vec` validate before writing and append one newline. Canonical
encoding recursively sorts JSON object keys through `serde_json::Value` and preserves
array order. It is deterministic for this Rust crate, not RFC 8785 or a cross-language
hashing format. In particular, typed `f64` values may normalize `1` to `1.0`.

## Validation behavior

```rust
let issues = jcad_format::validate(&document);
for issue in issues {
    eprintln!("{} {}: {}", issue.code, issue.path, issue.message);
}
```

Serde enforces the typed document shape. The explicit validator covers finite values,
minimum/unique lists, stable-id uniqueness, typed sketch references, parameter scope,
profiles, earlier-feature dependencies, body availability, face planes, topology
lineage/adjacency, and modifier edge selections.

## Current limits

- This crate does not run a Draft 2020-12 engine. The repository JSON Schemas remain
  the normative structural contract; run the root schema checks for conformance tests.
- It does not evaluate expressions, solve constraints, prove profile closure, verify
  plane-frame orthonormality, or execute geometry.
- It does not impose application-specific byte, collection, expression, or compute
  limits.

Expected result: all canonical examples decode,
validate, and round-trip, and malformed shape/reference fixtures fail.

## Compatibility

| Crate version | JCAD part | Embedded sketch | Minimum Rust | Publication |
| --- | --- | --- | --- | --- |
| `0.1.0-alpha.0` | `0.1` | `v0` | `1.85` | Source checkout only |

Unknown tagged variants and unsupported versions fail explicitly. The JSON Schemas
remain normative; Serde and the explicit validator are a reference implementation.

Crate code and this crate README are MIT licensed. Repository schemas, examples,
and implementer documentation are CC0 1.0 Universal.
