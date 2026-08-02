# 8. Conformance Checklist

**Audience:** implementers preparing a compatibility claim. **Goal:** verify the
reader, writer, rebuild engine, and evidence package.
**Prerequisite:** complete the [compatibility chapter](07-compatibility-and-limitations.md).

## Repository checks

```bash
npm install
npm test
```

Expected result: all five `.jcad` examples validate against JCAD part `0.1` and the
registered sketch `v0` schema; every documentation link and diagram asset resolves.

## Reader

- [ ] Bound input and decode UTF-8/JSON without code evaluation.
- [ ] Dispatch on `format`, `version`, and optional `$schema`.
- [ ] Register both local Draft 2020-12 schemas.
- [ ] Run semantic uniqueness, typed-reference, scope, history, and topology checks.
- [ ] Preserve metadata and unknown namespaced extensions.
- [ ] Return structured stage-specific diagnostics.

## Writer

- [ ] Preserve ids, source array order, expressions, and topology lineage.
- [ ] Emit finite JSON numbers, UTF-8, and a final newline.
- [ ] Reparse, revalidate, and compare semantic/canonical source.
- [ ] Use atomic or revisioned persistence with stale-write detection.
- [ ] Exclude meshes, runtime handles, and viewer state.

## Rebuild engine

- [ ] Publish capability preflight for every schema feature.
- [ ] Resolve expressions deterministically with units/cycle diagnostics.
- [ ] Solve constraints and retain stable source-index diagnostics.
- [ ] Resolve world and face planes without guessing fallbacks.
- [ ] Validate profile geometry before kernel mutation.
- [ ] Execute source history in order with explicit body ownership.
- [ ] Map semantic topology without persisting tessellation indices.
- [ ] Keep source editable after exact, degraded, or failed rebuilds.

## Fixture set

| Fixture | Purpose |
| --- | --- |
| [00-empty.jcad](../../examples/parts/00-empty.jcad) | Required root and empty history |
| [01-rectangle-extrude.jcad](../../examples/parts/01-rectangle-extrude.jcad) | Parameters, constraints, material, closed loop, new body |
| [02-two-extrudes.jcad](../../examples/parts/02-two-extrudes.jcad) | Multiple sketches and bodies |
| [03-face-sketch-cut.jcad](../../examples/parts/03-face-sketch-cut.jcad) | Face plane, circle, through-all cut |
| [04-circular-boolean-demo.jcad](../../examples/parts/04-circular-boolean-demo.jcad) | Circular cut and joined boss |

Add negative fixtures for required fields, extra fields, enums, duplicates, mistyped
references, forward references, expression cycles, invalid profiles, solve failures,
unsupported capabilities, geometry failures, and unresolved topology.

## Evidence to publish

Record implementation version, schema ids, validation layers, fixture hashes, command
lines, round-trip outcomes, rebuild capability matrix, solver/geometry settings, and
known failures. A source-conformance claim must not imply unsupported rebuild behavior.

Next, run this checklist against an independent reader and publish its fixture results.

[Previous: Compatibility and limitations](07-compatibility-and-limitations.md) | [Back to overview](README.md)
