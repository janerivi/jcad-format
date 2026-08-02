# 7. Compatibility and Limitations

**Audience:** integration and SDK maintainers. **Goal:** distinguish source
conformance from execution capability. **Prerequisite:** [rebuilding models](06-rebuilding-models.md).

## Support claims

| Claim | Meaning |
| --- | --- |
| Parse support | JSON can be decoded and version-dispatched |
| Source conformance | Shape and semantic references validate and can round-trip |
| Rebuild support | Every record in this document can execute in this engine |

Do not advertise full JCAD support based only on parsing. Publish a capability matrix
for constraints, expressions, planes, profiles, feature types, boolean operations,
edge modifiers, and topology mapping.

## v0.1 limitations

- The format models parts, not assemblies, mates, drawings, or manufacturing plans.
- There is no external-resource or multi-file dependency mechanism.
- Sketch entities are point, line, circle, and arc only.
- Tangent, symmetric, equal-angle, and driven/reference dimensions are absent.
- Feature kinds are extrude, revolve, fillet, and chamfer only.
- Chamfer supports equal-distance mode only; fillet is constant-radius.
- There is no general transform or arbitrary datum-plane construction feature.
- Tolerances, kernel precision, healing policy, and tessellation settings are not source.
- Plane-frame vectors are shape-validated but not proven orthonormal by the schema.
- Parameter units are free-form and require dimensional interpretation.
- Sketch angle fields retain degree-specific semantics.
- Schema defaults are annotations and are not automatically inserted.

## Failure taxonomy

| Stage | Example | Required behavior |
| --- | --- | --- |
| Decode | Invalid UTF-8 or JSON | Reject with location where available |
| Version | Unsupported format/version/schema id | Dispatch separately or reject |
| Shape | Missing or unknown closed-object field | Reject as non-v0.1 |
| Semantics | Missing or mistyped id reference | Report path and stable ids |
| Expression | Unknown symbol, cycle, unit mismatch | Preserve source; block affected history |
| Solve | Inconsistent/non-convergent sketch | Return constraint diagnostics |
| Capability | Valid but unsupported feature | Reject before model mutation |
| Geometry | Open profile or failed boolean | Fail the feature with context |
| Topology | Declared id cannot map | Mark unresolved; never guess |
| Write | Round-trip or revision conflict | Preserve previous revision |

## Forward compatibility

Dispatch on `format` and `version`; do not coerce future versions into v0.1. Unknown
core fields remain errors. Namespaced `extensions` are the v0.1 preservation channel,
but require explicit capability before execution.

A future version should publish a new immutable schema id, define migration and loss
behavior, add bidirectional fixtures, and keep old readers unchanged.

Expected result is an honest per-document compatibility decision. Known limitations
remain visible in user-facing diagnostics and implementation reports.

[Previous: Rebuilding models](06-rebuilding-models.md) | [Next: Conformance checklist](08-conformance-checklist.md)
