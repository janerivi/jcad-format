# JCAD v0.1 Implementer Guide

This guide explains how to add `.jcad` support to a CAD application, service,
converter, SDK, or analysis tool. It is based only on the versioned schemas and
examples in this repository.

## Guide contract

| Item | Value |
| --- | --- |
| Audience | CAD, geometry, solver, import/export, and SDK implementers |
| Goal | Parse, validate, preserve, write, and analytically rebuild JCAD v0.1 models |
| Prerequisites | JSON Schema Draft 2020-12, JSON, and basic parametric CAD concepts |
| Component versions | JCAD part `0.1`; embedded sketch block `v0` |
| Commands | Run `npm install`, `npm test`, and `cargo test --workspace --locked` from the repository root |
| Expected result | Every checked-in example validates and round-trips in both helper libraries; documentation links resolve |
| Failure modes | Invalid JSON, unsupported version, schema errors, broken references, unresolved dimensions, failed sketch solves, or unsupported geometry operations |
| Known limitations | See [Compatibility and limitations](07-compatibility-and-limitations.md) |
| Next steps | Begin with [The format contract](01-format-contract.md) and finish with the [conformance checklist](09-conformance-checklist.md) |

Authoritative sources:

- [JCAD part schema](../../schema/jcad-part-v0.1.schema.json)
- [Embedded sketch schema](../../schema/jcad-sketch-v0.schema.json)
- [Conforming examples](../../examples/parts/)

## Mental model

```mermaid
flowchart LR
  J[".jcad analytical source"] --> P["Parse JSON"]
  P --> V["Validate shape and references"]
  V --> R["Resolve dimensions"]
  R --> S["Solve sketches"]
  S --> H["Replay ordered features"]
  H --> G["Build analytical geometry"]
  G --> D["Generate replaceable derivatives"]
```

A `.jcad` file is the source of truth. It intentionally omits meshes, thumbnails,
viewer state, recovery records, and runtime geometry handles. A conforming CAD
implementation rebuilds those derivatives from the source.

## Reading path

1. [The format contract](01-format-contract.md)
2. [Sketches and constraints](02-sketches-and-constraints.md)
3. [Features, bodies, and topology](03-features-bodies-and-topology.md)
4. [Parsing and validation](04-parsing-and-validation.md)
5. [Writing and round trips](05-writing-and-round-trips.md)
6. [Rebuilding models](06-rebuilding-models.md)
7. [Compatibility and limitations](07-compatibility-and-limitations.md)
8. [Reference helper libraries](08-helper-libraries.md)
9. [Conformance checklist](09-conformance-checklist.md)

## Quick start

```bash
npm install
npm test
cargo test --workspace --locked
```

These commands register both schemas locally, validate all complete `.jcad` examples,
exercise both helper implementations, check every relative documentation link, and
verify diagram assets.

[Next: The format contract](01-format-contract.md)
