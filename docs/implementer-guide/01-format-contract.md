# 1. The Format Contract

**Audience:** implementers defining file detection, document models, and persistence.
**Goal:** recognize JCAD v0.1 and preserve every authoritative field.
**Prerequisite:** [guide overview](README.md).

## Source boundary

JCAD is standalone UTF-8 JSON stored with the `.jcad` extension. It is complete
analytical source and must not depend on a stored mesh, cache, thumbnail,
application database, or private runtime state.

```mermaid
flowchart TD
  A["part.jcad"] --> B["Parameters and expressions"]
  A --> C["Sketches and constraints"]
  A --> D["Ordered feature history"]
  A --> E["Semantic topology"]
  B --> F["Reconstructed editable model"]
  C --> F
  D --> F
  E --> F
```

## Root object

The schema requires six root members. Unknown root members are rejected because the
object is closed.

| Field | Required | Contract |
| --- | --- | --- |
| `$schema` | No | When present, identifies the v0.1 schema |
| `format` | Yes | Literal `"jcad"` |
| `version` | Yes | Literal `"0.1"` |
| `id` | Yes | Non-empty stable part id |
| `name` | No | Non-empty display label; references still use `id` |
| `description` | No | Free text |
| `metadata` | No | Open JSON object for non-contract metadata |
| `units` | Yes | Closed object with `length` and `angle` |
| `material` | No | Closed material reference |
| `parameters` | No | Map keyed by stable parameter id |
| `sketches` | Yes | At least one embedded sketch block |
| `features` | Yes | Ordered feature history; may be empty |
| `extensions` | No | Open map for namespaced preservation payloads |

The smallest checked-in document is [00-empty.jcad](../../examples/parts/00-empty.jcad).

```jsonc
{
  "$schema": "https://schema.prospercad.dev/jcad-part/v0.1.json",
  "format": "jcad",
  "version": "0.1",
  "id": "part_empty",
  "units": { "length": "mm", "angle": "deg" },
  "sketches": [
    { "id": "sk_base", "plane": "XY", "entities": [], "constraints": [] }
  ],
  "features": []
}
```

## Units and coordinates

Length units are `mm`, `cm`, `m`, `in`, and `ft`. Angle units are `deg` and `rad`.
Do not infer units from a filename or locale. Parameter `unit` is free-form in v0.1,
so dimensional compatibility requires an interpretation-time check.

Sketch fields `a0`, `a1`, and constraint `deg` are explicitly degree-based. Their
field-specific rule still applies when the document angle unit is `rad`.

JCAD v0.1 has no general part, body, feature, or entity transform. Two-dimensional
sketch coordinates enter 3D through their world or face plane. Custom placement is
limited to plane origin, offset, orientation, and optional frame data.

## Material

`material` requires `system` and `id`. Identifier systems are `UNS`, `AA`, `EN`,
`ISO`, `ASTM`, `SAE`, `AISI`, and `custom`. Optional `name`, `specification`, and
`condition` keep identity separate from procurement state. Optional appearance values
are display hints, not engineering authority.

## Metadata and extensions

Use `metadata` for descriptive data that does not change modelling semantics. Use a
collision-resistant key inside `extensions` for optional contracts that unaware
consumers should preserve:

```jsonc
"extensions": {
  "org.example.analysis": { "version": "1.0", "reviewed": true }
}
```

An unaware consumer may preserve extension JSON, but must not claim to execute its
semantics. New core modelling fields require a future format version.

## Detection and defaults

Check the file/media signal, `format`, `version`, and optional `$schema`. The extension
is a hint, not proof. JSON Schema `default` annotations do not mutate input; readers
must apply documented defaults during interpretation while preserving source omission
unless their writing policy says otherwise.

Expected result is an in-memory source document retaining ids, array order, optional
fields, metadata, and extensions. Reject unsupported versions, extra closed-object
members, invalid enums, missing required data, and non-finite runtime numbers.

[Previous: Overview](README.md) | [Next: Sketches and constraints](02-sketches-and-constraints.md)
