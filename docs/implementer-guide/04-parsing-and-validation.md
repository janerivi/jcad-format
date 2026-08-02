# 4. Parsing and Validation

**Audience:** reader, API, and service implementers. **Goal:** turn untrusted bytes
into a validated source document with useful diagnostics.
**Prerequisite:** [features and topology](03-features-bodies-and-topology.md).

Validation is layered. JSON Schema proves structural conformance. Semantic validation
adds uniqueness, typed references, parameter scope, history order, body state, and
topology. Rebuild validation proves executable geometry.

```mermaid
flowchart TD
  B["Bounded UTF-8 bytes"] --> J["JSON parse"]
  J --> SH["Draft 2020-12 validation"]
  SH --> SE["Semantic reference validation"]
  SE --> CP["Capability preflight"]
  CP --> RB["Solve and rebuild"]
```

## Register both schemas

The part schema references the sketch schema by stable `$id`. Register the local sketch
schema before compiling the part schema; do not require network resolution.

```js
import Ajv2020 from "ajv/dist/2020.js";

const ajv = new Ajv2020({ allErrors: true, strict: true });
ajv.addSchema(sketchSchema, sketchSchema.$id);
const validateJcad = ajv.compile(partSchema);
```

The repository's [validation script](../../scripts/validate-examples.mjs) is a complete
runnable implementation of this shape-validation layer.

## Semantic checks

After schema success, check:

- unique part-local sketch, entity, feature, body, face, and edge ids;
- entity and constraint references with correct target types;
- parameter references and scope conflicts;
- profile ids and allowed entity types;
- feature dependencies referring only to available prior history;
- target body availability for join, cut, intersect, fillet, and chamfer;
- face-plane feature/body/face availability at that history point;
- topology adjacency, predecessor, and selection references;
- finite runtime values and geometrically valid frames/profiles.

Return all independent issues when practical. A useful issue contains machine-readable
`code`, JSON `path`, human `message`, and related stable ids.

## Capability preflight

Schema-valid does not mean executable by every CAD engine. Before mutation, report
support for entity/constraint kinds, expressions, units, plane forms, profiles,
feature types, boolean operations, extents, edge modifiers, and topology mapping.

## Untrusted input limits

The schema does not bound byte size, array counts, expression complexity, solver time,
or tessellation. Apply product-specific limits to JSON depth, ids, expressions,
entities, constraints, features, topology records, solver iterations, and geometry
operations. Never execute expressions as host-language source.

Expected result is a versioned source object that passes shape and semantic validation.
Keep syntax, schema, semantic, capability, solve, and geometry failures distinguishable.

[Previous: Features and topology](03-features-bodies-and-topology.md) | [Next: Writing and round trips](05-writing-and-round-trips.md)
