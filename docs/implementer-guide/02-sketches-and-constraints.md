# 2. Sketches and Constraints

**Audience:** sketch editors, solver adapters, and importers. **Goal:** reconstruct
each 2D sketch, its plane, entities, dimensions, and constraints.
**Prerequisite:** [format contract](01-format-contract.md).

JCAD v0.1 embeds sketch blocks governed by the
[sketch v0 schema](../../schema/jcad-sketch-v0.schema.json). The schema's historical
identifier is immutable for v0 compatibility; it is the embedded JCAD sketch contract.

![A parameterized rectangular sketch and its extruded body](illustrations/rectangle-extrude.svg)

## Sketch root and parameter scope

Every sketch requires `id`, `plane`, `entities`, and `constraints`. Optional `name`
and `description` are presentation data. Document parameters are visible in every
sketch. Sketch-local parameters are visible only inside that sketch and should not
shadow document parameter ids.

```mermaid
flowchart LR
  DP["Document parameters"] --> SC["Sketch scope"]
  LP["Sketch parameters"] --> SC
  SC --> EN["Entity dimensions"]
  SC --> CO["Constraint dimensions"]
  EN --> SO["2D solve"]
  CO --> SO
```

## Planes

| Form | Required fields | Meaning |
| --- | --- | --- |
| Datum string | `"XY"`, `"YZ"`, or `"XZ"` | Origin-aligned world plane |
| World plane | `kind: "world"`, `plane` | Datum plane with optional origin and offset |
| Face plane | `kind: "face"`, `feature`, `body`, `face` | Stable face from earlier history |

A face plane can add `orientation`, `offset`, and a fallback `frame`. A frame requires
`origin`, `uAxis`, `vAxis`, and `normal` vectors. Validate normalization,
orthogonality, and handedness during rebuild; the schema verifies vector shape only.

## Entities

Build an id map, reject duplicates, then resolve typed references.

| Type | Required fields | References |
| --- | --- | --- |
| `point` | `id`, `x`, `y` | Coordinates are solver starting/current values |
| `line` | `id`, `p0`, `p1` | Endpoints reference points |
| `circle` | `id`, `center`, `r` | Center references a point |
| `arc` | `id`, `center`, `r`, `a0`, `a1` | Center references a point; angles are degrees |

Each entity may have `name` and `construction`. Construction geometry remains
referenceable but should not create material profiles unless a later contract permits it.

Every sketch also has three implicit, fixed datum references. They are not serialized in
`entities`, but constraint fields may reference them by stable id:

| Datum | Id | Constraint entity type |
| --- | --- | --- |
| Origin | `datum:sketch:origin` | `point` at local `(0, 0)` |
| Local X axis | `datum:sketch:x-axis` | `line` along the frame U basis |
| Local Y axis | `datum:sketch:y-axis` | `line` along the frame V basis |

The entire `datum:sketch:` namespace is reserved for format-defined references. Reject
authored entities that use it. Datum references are available only where the constraint
catalog expects a compatible point or line; profile and feature references still resolve
only authored entities.

## Dimensions and expressions

A dimension is one of:

```jsonc
12.5
{ "param": "width" }
{ "expression": "width / 2 + 1 mm" }
```

A parameter requires numeric `value` and may include `name`, `unit`, and `expression`.
`value` is the last resolved value for inspection and simple readers. Expressions are
durable source. Evaluate them with a deterministic, dimension-aware language; never
pass them to a host-language evaluator.

## Constraint catalog

| Type | References | Dimension |
| --- | --- | --- |
| `coincident` | points `a`, `b` | None |
| `fixed` | `point` | None |
| `horizontal`, `vertical` | `line` | None |
| `distance` | points `a`, `b` | `d` |
| `radius` | circle/arc in `circle` | `r` |
| `diameter` | circle/arc in `circle` | `d` |
| `parallel`, `perpendicular`, `line_coincident`, `equal_length` | lines `a`, `b` | None |
| `angle` | lines `a`, `b` | `deg` |
| `point_on_line`, `midpoint` | `point`, `line` | None |
| `point_line_distance` | `point`, `line` | `d` |
| `equal_radius`, `concentric` | circles/arcs `a`, `b` | None |
| `point_on_circle` | `point`, circle/arc in `circle` | None |

Constraint order is useful for stable diagnostics. Preserve it even when a solver
treats constraints as an unordered system.

## Profiles

Features select sketch geometry with `closed_loop` or `circle` profiles. A closed loop
contains ordered line/arc ids. A circle profile contains one circle id. Beyond schema
checks, verify continuity, closure, winding, non-self-intersection, and positive radii.

Expected result is a solved or explicitly under-constrained 2D profile with stable
source ids. Do not silently build from stale coordinates after an inconsistent solve.

[Previous: Format contract](01-format-contract.md) | [Next: Features and topology](03-features-bodies-and-topology.md)
