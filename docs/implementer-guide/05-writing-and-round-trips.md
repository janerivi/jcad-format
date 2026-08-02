# 5. Writing and Round Trips

**Audience:** exporters, editors, and persistence services. **Goal:** write valid,
reviewable JCAD without losing analytical intent.
**Prerequisite:** [parsing and validation](04-parsing-and-validation.md).

## Preserve semantics

A writer must retain stable ids, ordered arrays, dimension source forms, metadata,
namespaced extensions, topology lineage, and enough numeric precision to reconstruct
the analytical input. Display-name changes must not rewrite id references.

Do not replace source coordinates with transient solver output or write meshes,
runtime handles, or interpreted defaults back into source unless an explicit modelling
edit requires it.

```mermaid
flowchart LR
  S["Editable source"] --> V["Validate"]
  V --> J["Serialize UTF-8 JSON"]
  J --> P["Parse again"]
  P --> V2["Validate again"]
  V2 --> C["Compare semantic/canonical form"]
```

## Deterministic source layout

JSON object order is not semantic, but stable layout produces useful diffs:

1. Emit `$schema`, `format`, `version`, and `id` first.
2. Emit presentation data, units, material, and parameters.
3. Emit `sketches`, `features`, then `extensions`.
4. Preserve every source array order.
5. Sort newly generated maps by stable id; do not reorder edited maps unexpectedly.
6. Emit finite decimal numbers, UTF-8, two-space indentation, and one final newline.

For hashes and equality, define one canonical algorithm. A practical local algorithm
recursively sorts object keys while preserving array order and emits compact JSON.
Document the exact algorithm; do not call it a general JSON canonicalization standard
unless it implements one.

## Round-trip test

```js
const parsed = JSON.parse(input);
assertSchemaAndSemantics(parsed);
const output = JSON.stringify(parsed, null, 2) + "\n";
const reparsed = JSON.parse(output);
assertSchemaAndSemantics(reparsed);
assert.deepEqual(canonical(reparsed), canonical(parsed));
```

Also test that unknown namespaced extension payloads survive. Unknown fields in closed
schema objects remain errors and should not be preserved as if they were valid v0.1.

## Safe persistence

Write to a temporary sibling and atomically replace the destination, or create an
immutable storage revision and update its logical pointer after validation. Compare a
revision or canonical source hash before concurrent writes so stale edits conflict
instead of overwriting newer source.

Expected result is a reparsable, schema-valid document with equivalent analytical
meaning. Fail on invalid values, extension loss, reference loss, canonical mismatch,
partial writes, and concurrent revision conflicts.

[Previous: Parsing and validation](04-parsing-and-validation.md) | [Next: Rebuilding models](06-rebuilding-models.md)
