# 6. Rebuilding Models

**Audience:** CAD engine and geometry-kernel implementers. **Goal:** rebuild all
supported analytical body states while retaining editability and diagnostics.
**Prerequisite:** [writing and round trips](05-writing-and-round-trips.md).

Complete reconstruction means executing every record an implementation claims to
support, or failing transparently with the source intact.

```mermaid
flowchart TD
  DOC["Validated JCAD"] --> EXP["Expression/parameter engine"]
  EXP --> SK["Sketch solver"]
  SK --> FR["Plane/frame resolver"]
  FR --> HI["History interpreter"]
  HI --> GK["Geometry adapter"]
  GK --> TM["Semantic topology mapper"]
  TM --> OUT["Bodies, diagnostics, replaceable meshes"]
```

## Transient rebuild state

Keep source separate from execution state:

```ts
interface RebuildState {
  source: JcadPartDocument;
  resolvedParameters: Map<string, number>;
  solvedSketches: Map<string, SolvedSketch>;
  bodies: Map<string, GeometryBody>;
  faces: Map<string, GeometryFace>;
  edges: Map<string, GeometryEdge>;
  diagnostics: Diagnostic[];
}
```

Never serialize geometry objects or render ids into `.jcad`.

## End-to-end algorithm

1. Parse and run structural plus semantic validation.
2. Preflight expression, solver, feature, boolean, and topology capabilities.
3. Evaluate document parameters in dependency order, then sketch-local parameters.
4. Resolve dimensions and solve each sketch needed by the next feature.
5. Resolve the sketch world/face frame. Prefer the live semantic face; use an explicit
   stored frame only as a declared fallback.
6. Convert the selected profile into analytical curves and validate closure/degeneracy.
7. Execute each feature in source order and publish its result body state.
8. Map declared faces and edges using ids, profile lineage, adjacency, and predecessors.
9. Generate meshes/exports from rebuilt bodies as disposable derivatives.
10. Return exact, degraded, or failed status with stable feature-scoped diagnostics.

## Feature dispatch

```js
for (const feature of document.features) {
  assertDependenciesAvailable(feature, state);
  if (feature.type === "extrude") executeExtrude(feature, state);
  else if (feature.type === "revolve") executeRevolve(feature, state);
  else if (feature.type === "fillet") executeFillet(feature, state);
  else if (feature.type === "chamfer") executeChamfer(feature, state);
  else throw unsupportedFeature(feature);
  mapDeclaredTopology(feature, state);
}
```

This is conceptual. Geometry adapters still own transactions, tolerance, healing,
booleans, and topology naming.

## Face-attached through cut

For [03-face-sketch-cut.jcad](../../examples/parts/03-face-sketch-cut.jcad):

1. Build the base extrusion and map its declared top face.
2. Resolve the hole sketch against that face and orientation.
3. Solve the circular profile in the face frame.
4. Measure the target body along the negative normal for `through_all`.
5. Cut the target, retain the resulting body id, and publish the hole wall face.

Do not silently place an unresolved face sketch on a world plane.

Expected result is a set of editable body states and semantic topology mappings while
the original source remains unchanged. Failures identify expression, sketch, plane,
profile, feature, body, geometry, and topology causes plus affected downstream features.

[Previous: Writing and round trips](05-writing-and-round-trips.md) | [Next: Compatibility and limitations](07-compatibility-and-limitations.md)
