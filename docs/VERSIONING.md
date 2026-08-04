# JCAD Versioning And Compatibility

## Version Axes

JCAD has independent version axes:

| Axis | Current value | Where declared |
| --- | --- | --- |
| Part format | `0.1` | Root document `version` and part schema |
| Embedded sketch | `v0` | Referenced sketch schema identifier |
| TypeScript helper | `0.1.0-alpha.0` | npm package metadata |
| Rust helper | `0.1.0-alpha.0` | Cargo package metadata |

A helper version does not change the format version. A reader must inspect the
document's format/version and reject unsupported versions explicitly.

## Pre-1.0 Policy

JCAD 0.1 is experimental. Pin an exact Git commit or helper version. Before 1.0,
schema and helper changes may be incompatible, but incompatibility must still be
intentional, documented in `CHANGELOG.md`, represented by fixtures, and accompanied
by migration guidance when practical.

A new format version is required when a change:

- makes a previously conforming document invalid;
- permits documents that an existing conforming reader cannot interpret safely;
- changes feature, reference, ordering, unit, or reconstruction meaning;
- changes required fields or tagged variant meaning;
- changes preservation requirements for unknown data.

Editorial clarifications and diagnostics may change without a format-version bump
only when accepted documents and required reconstruction behavior do not change.

## Reader Rules

- Reject unknown `format` values and unsupported versions.
- Validate structure before semantic references.
- Preserve supported namespaced extensions when performing a preserving round trip.
- Distinguish schema conformance from geometry-execution capability.
- Never silently reinterpret a newer document as an older version.

## Writer Rules

- Emit the oldest version that fully represents the intended model.
- Preserve array order where the schema assigns order meaning.
- Do not add undeclared fields to closed schema objects.
- Record migration as an explicit operation; do not mutate user source invisibly.

The deterministic encoders are stable within each helper implementation. They are
not RFC 8785 and are not currently a cross-language content-hash contract.
