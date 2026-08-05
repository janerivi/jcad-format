# 3. Features, Bodies, and Topology

**Audience:** history engines and geometry adapters. **Goal:** interpret ordered
features and preserve durable body, face, and edge references.
**Prerequisite:** [sketches and constraints](02-sketches-and-constraints.md).

![A face-attached circular sketch producing a through-all cut](illustrations/face-sketch-cut.svg)

`features` is ordered modelling history. Execute array order while validating explicit
dependencies, sketch-plane references, target bodies, and topology references.

```mermaid
flowchart LR
  S0["base sketch"] --> E0["base extrude"]
  E0 --> B0["body"]
  E0 --> F0["stable top face"]
  F0 --> S1["face sketch"]
  S1 --> E1["through cut"]
  B0 --> E1
```

## Extrude

Required: `id`, `type: "extrude"`, `sketch`, `profile`, `distance`, and `topology`.

| Field | Values |
| --- | --- |
| `extent` | `distance` (default) or `through_all` |
| `operation` | `new_body` (default), `join`, `cut`, or `intersect` |
| `targetBody` | Required semantically for body-modifying operations |
| `direction` | `positive` (default), `negative`, or `symmetric` |
| `resultBody` | Stable resulting body id |
| `dependsOn` | Unique feature-id list |

For `through_all`, derive an execution depth from current target geometry while
retaining the stored positive distance as source fallback.

## Revolve

Required: `id`, `type: "revolve"`, `sketch`, `profile`, `axis`, `extent`,
`operation`, and `topology`. The axis is either a sketch line reference or an
explicit world-space origin plus non-zero direction. `partial` extent
requires `angle`; `full` does not. Distribution is `one_sided` or `symmetric`, and
`reversed` defaults to false. Body-operation fields follow extrude semantics.

## Fillet and chamfer

Both modify `targetBody` through a non-empty unique `edges` list and require
`dependsOn` plus `topology`. Fillet adds `radius`. Chamfer always adds `distance`
and selects `equal_distance`, `two_distance`, or `distance_angle` mode.

`equal_distance` owns no additional fields. `two_distance` owns `secondDistance`;
`distance_angle` owns `angle` in the document angle unit. Both asymmetric modes
require a durable semantic `referenceFace`. Optional `flip` deterministically moves
first-distance ownership to the other exact face adjacent to each selected edge.
Consumers must resolve this identity through kernel topology lineage, never through
tessellation order, triangle normals, or kernel face enumeration.

Optional `selectionProvenance` records `individual`, `face_boundary`, or
`tangent_chain` selection. Face-boundary mode requires `adjacentFace` and may carry
exact `boundaryWires`: one `outer` wire plus any `hole` wires. Every selected edge
must occur exactly once across those wires. Provenance explains how selection was
made; the ordered `edges` list remains authoritative.

## Semantic topology

Features publish stable topology ids. Later features reference these ids rather than
tessellation indices or opaque runtime handles.

Face records require `id` and may include `name`, `role`, `profileEdge`,
`predecessorRefs`, and `description`. Roles are `start_cap`, `end_cap`, `side`,
`cut_wall`, `blend`, `chamfer`, `result`, and `unknown`. `result` records
materialize exact generated topology selected by a downstream feature. Blend/chamfer faces require one or
more predecessor references so aggregate analytic transitions retain complete lineage.

Edge records require `id` and one or two unique `adjacentFaces`. Optional fields are
`name`, `role`, `profileEdge`, `profileVertex`, `curveKind`, `predecessorRefs`, and
`description`. Curve kinds are `line`, `circle`, `arc`, and `other`.

```mermaid
flowchart LR
  PE["profile edge"] --> SF["semantic side face"]
  SF --> SE["semantic body edge"]
  SE --> FM["fillet/chamfer target"]
  FM --> NF["new face with predecessor"]
```

Roles are hints. Durable selection uses ids, adjacency, and lineage. If a topology id
cannot map after rebuild, report it as unresolved rather than selecting nearby geometry.

Expected result is an ordered set of body states plus a semantic topology map. A failed
feature should identify affected downstream features while leaving source inspectable.

[Previous: Sketches and constraints](02-sketches-and-constraints.md) | [Next: Parsing and validation](04-parsing-and-validation.md)
