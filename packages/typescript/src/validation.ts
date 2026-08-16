import { Ajv2020, type ErrorObject } from "ajv/dist/2020.js";

import { JCAD_PART_SCHEMA, JCAD_SKETCH_SCHEMA } from "./generated-schemas.js";
import { isReservedSketchDatumId, sketchDatumEntityType } from "./sketch-datums.js";
import type {
  JcadConstraint,
  JcadDocument,
  JcadEntity,
  JcadFeature,
  JcadNumber,
  JcadProfileCurveUse,
  JcadSketch,
} from "./types.js";

export type JcadValidationStage = "syntax" | "schema" | "reference" | "encoding";

export interface JcadValidationIssue {
  stage: JcadValidationStage;
  code: string;
  path: string;
  message: string;
  relatedIds?: string[];
}

export interface JcadValidationResult {
  valid: boolean;
  issues: JcadValidationIssue[];
}

export interface JcadValidationOptions {
  references?: boolean;
  repairableTopology?: boolean;
}

export class JcadError extends Error {
  readonly issues: readonly JcadValidationIssue[];

  constructor(message: string, issues: readonly JcadValidationIssue[], options?: ErrorOptions) {
    super(message, options);
    this.name = "JcadError";
    this.issues = issues;
  }
}

const ajv = new Ajv2020({
  allErrors: true,
  strict: true,
  strictRequired: false,
  strictTypes: false,
});

ajv.addSchema(JCAD_SKETCH_SCHEMA as object, JCAD_SKETCH_SCHEMA.$id);
const validateSchema = ajv.compile(JCAD_PART_SCHEMA as object);

export function validateJcadSchema(value: unknown): JcadValidationResult {
  const valid = validateSchema(value);
  return valid
    ? { valid: true, issues: [] }
    : { valid: false, issues: (validateSchema.errors ?? []).map(schemaIssue) };
}

export function validateJcadReferences(document: JcadDocument, options: JcadValidationOptions = {}): JcadValidationResult {
  const issues: JcadValidationIssue[] = [];
  const documentParameters = new Set(Object.keys(document.parameters ?? {}));
  const sketches = new Map<string, { sketch: JcadSketch; index: number; entities: Map<string, JcadEntity> }>();

  for (const [sketchIndex, sketch] of document.sketches.entries()) {
    const sketchPath = `/sketches/${sketchIndex}`;
    if (sketches.has(sketch.id)) {
      addIssue(issues, "duplicate_id", `${sketchPath}/id`, `Duplicate sketch id ${quoted(sketch.id)}.`, [sketch.id]);
    }

    const entities = new Map<string, JcadEntity>();
    for (const [entityIndex, entity] of sketch.entities.entries()) {
      const path = `${sketchPath}/entities/${entityIndex}`;
      if (isReservedSketchDatumId(entity.id)) {
        addIssue(issues, "reserved_entity_id", `${path}/id`, `Entity id ${quoted(entity.id)} is reserved for implicit sketch datum geometry.`, [sketch.id, entity.id]);
      }
      if (entities.has(entity.id)) {
        addIssue(issues, "duplicate_id", `${path}/id`, `Duplicate entity id ${quoted(entity.id)} in sketch ${quoted(sketch.id)}.`, [sketch.id, entity.id]);
      } else {
        entities.set(entity.id, entity);
      }
    }

    sketches.set(sketch.id, { sketch, index: sketchIndex, entities });
    validateSketchReferences(sketch, sketchPath, entities, documentParameters, issues);
  }

  validateFeatureHistory(document, sketches, documentParameters, issues);
  const reported = options.repairableTopology
    ? issues.filter((issue) => !isRepairableTopologyIssue(issue))
    : issues;
  return { valid: reported.length === 0, issues: reported };
}

export function validateJcad(value: unknown, options: JcadValidationOptions = {}): JcadValidationResult {
  const schema = validateJcadSchema(value);
  if (!schema.valid || options.references === false) {
    return schema;
  }
  return validateJcadReferences(value as JcadDocument, options);
}

export function assertValidJcad(value: unknown, options: JcadValidationOptions = {}): JcadDocument {
  const result = validateJcad(value, options);
  if (!result.valid) {
    throw new JcadError("Invalid JCAD document.", result.issues);
  }
  return value as JcadDocument;
}

function validateSketchReferences(
  sketch: JcadSketch,
  sketchPath: string,
  entities: Map<string, JcadEntity>,
  documentParameters: Set<string>,
  issues: JcadValidationIssue[],
): void {
  for (const parameter of Object.keys(sketch.parameters ?? {})) {
    if (documentParameters.has(parameter)) {
      addIssue(
        issues,
        "parameter_shadowing",
        `${sketchPath}/parameters/${escapePointer(parameter)}`,
        `Sketch parameter ${quoted(parameter)} shadows a document parameter.`,
        [sketch.id, parameter],
      );
    }
  }
  const parameters = new Set([...documentParameters, ...Object.keys(sketch.parameters ?? {})]);
  if (typeof sketch.plane !== "string" && sketch.plane.offset !== undefined) {
    validateNumberRef(sketch.plane.offset, `${sketchPath}/plane/offset`, parameters, issues);
  }

  for (const [index, entity] of sketch.entities.entries()) {
    const path = `${sketchPath}/entities/${index}`;
    if (entity.type === "line") {
      requireEntity(entity.p0, "point", `${path}/p0`, entities, issues);
      requireEntity(entity.p1, "point", `${path}/p1`, entities, issues);
    } else if (entity.type === "circle") {
      requireEntity(entity.center, "point", `${path}/center`, entities, issues);
      validateNumberRef(entity.r, `${path}/r`, parameters, issues);
    } else if (entity.type === "arc") {
      requireEntity(entity.center, "point", `${path}/center`, entities, issues);
      validateNumberRef(entity.r, `${path}/r`, parameters, issues);
      validateNumberRef(entity.a0, `${path}/a0`, parameters, issues);
      validateNumberRef(entity.a1, `${path}/a1`, parameters, issues);
    }
  }

  for (const [index, constraint] of sketch.constraints.entries()) {
    validateConstraint(constraint, `${sketchPath}/constraints/${index}`, entities, parameters, issues);
  }
}

function validateConstraint(
  constraint: JcadConstraint,
  path: string,
  entities: Map<string, JcadEntity>,
  parameters: Set<string>,
  issues: JcadValidationIssue[],
): void {
  switch (constraint.type) {
    case "coincident":
    case "distance":
      requireConstraintEntity(constraint.a, "point", `${path}/a`, entities, issues);
      requireConstraintEntity(constraint.b, "point", `${path}/b`, entities, issues);
      if (constraint.type === "distance") validateNumberRef(constraint.d, `${path}/d`, parameters, issues);
      break;
    case "fixed":
      requireConstraintEntity(constraint.point, "point", `${path}/point`, entities, issues);
      break;
    case "horizontal":
    case "vertical":
      requireConstraintEntity(constraint.line, "line", `${path}/line`, entities, issues);
      break;
    case "radius":
      requireConstraintEntity(constraint.circle, ["circle", "arc"], `${path}/circle`, entities, issues);
      validateNumberRef(constraint.r, `${path}/r`, parameters, issues);
      break;
    case "diameter":
      requireConstraintEntity(constraint.circle, ["circle", "arc"], `${path}/circle`, entities, issues);
      validateNumberRef(constraint.d, `${path}/d`, parameters, issues);
      break;
    case "parallel":
    case "perpendicular":
    case "line_coincident":
    case "equal_length":
      requireConstraintEntity(constraint.a, "line", `${path}/a`, entities, issues);
      requireConstraintEntity(constraint.b, "line", `${path}/b`, entities, issues);
      break;
    case "angle":
      requireConstraintEntity(constraint.a, "line", `${path}/a`, entities, issues);
      requireConstraintEntity(constraint.b, "line", `${path}/b`, entities, issues);
      validateNumberRef(constraint.deg, `${path}/deg`, parameters, issues);
      break;
    case "point_on_line":
    case "midpoint":
      requireConstraintEntity(constraint.point, "point", `${path}/point`, entities, issues);
      requireConstraintEntity(constraint.line, "line", `${path}/line`, entities, issues);
      break;
    case "point_line_distance":
      requireConstraintEntity(constraint.point, "point", `${path}/point`, entities, issues);
      requireConstraintEntity(constraint.line, "line", `${path}/line`, entities, issues);
      validateNumberRef(constraint.d, `${path}/d`, parameters, issues);
      break;
    case "equal_radius":
    case "concentric":
      requireConstraintEntity(constraint.a, ["circle", "arc"], `${path}/a`, entities, issues);
      requireConstraintEntity(constraint.b, ["circle", "arc"], `${path}/b`, entities, issues);
      break;
    case "point_on_circle":
      requireConstraintEntity(constraint.point, "point", `${path}/point`, entities, issues);
      requireConstraintEntity(constraint.circle, ["circle", "arc"], `${path}/circle`, entities, issues);
      break;
  }
}

function validateFeatureHistory(
  document: JcadDocument,
  sketches: Map<string, { sketch: JcadSketch; index: number; entities: Map<string, JcadEntity> }>,
  documentParameters: Set<string>,
  issues: JcadValidationIssue[],
): void {
  const featureIds = new Set<string>();
  const bodies = new Set<string>();
  const faces = new Map<string, { feature: string; body?: string }>();
  const edges = new Map<string, { feature: string; body?: string }>();

  for (const [featureIndex, feature] of document.features.entries()) {
    const path = `/features/${featureIndex}`;
    if (featureIds.has(feature.id)) {
      addIssue(issues, "duplicate_id", `${path}/id`, `Duplicate feature id ${quoted(feature.id)}.`, [feature.id]);
    }

    for (const [dependencyIndex, dependency] of (feature.dependsOn ?? []).entries()) {
      if (!featureIds.has(dependency)) {
        addIssue(issues, "forward_feature_reference", `${path}/dependsOn/${dependencyIndex}`, `Feature dependency ${quoted(dependency)} must refer to an earlier feature.`, [feature.id, dependency]);
      }
    }

    const sketchRecord = "sketch" in feature ? sketches.get(feature.sketch) : undefined;
    if ("sketch" in feature && sketchRecord === undefined) {
      addIssue(issues, "missing_sketch", `${path}/sketch`, `Unknown sketch id ${quoted(feature.sketch)}.`, [feature.sketch]);
    }
    if (sketchRecord !== undefined && (feature.type === "extrude" || feature.type === "revolve")) {
      validateProfile(feature, path, sketchRecord.entities, issues);
      validateFacePlaneHistory(sketchRecord.sketch, `${path}/sketch`, featureIds, bodies, faces, issues);
    }

    if (feature.type === "extrude") {
      validateNumberRef(feature.distance, `${path}/distance`, documentParameters, issues);
    } else if (feature.type === "revolve") {
      if (feature.angle !== undefined) validateNumberRef(feature.angle, `${path}/angle`, documentParameters, issues);
      if (feature.axis.kind === "line" && sketchRecord !== undefined) {
        requireEntity(feature.axis.line, "line", `${path}/axis/line`, sketchRecord.entities, issues);
      } else if (feature.axis.kind === "explicit") {
        const { x, y, z } = feature.axis.direction;
        if (x === 0 && y === 0 && z === 0) {
          addIssue(issues, "zero_axis_direction", `${path}/axis/direction`, "Explicit revolve axis direction must be non-zero.", [feature.id]);
        }
      }
    } else if (feature.type === "fillet") {
      validateNumberRef(feature.radius, `${path}/radius`, documentParameters, issues);
      validateSelectedEdges(feature, path, edges, faces, issues);
    } else {
      validateNumberRef(feature.distance, `${path}/distance`, documentParameters, issues);
      if (feature.secondDistance !== undefined) validateNumberRef(feature.secondDistance, `${path}/secondDistance`, documentParameters, issues);
      if (feature.angle !== undefined) validateNumberRef(feature.angle, `${path}/angle`, documentParameters, issues);
      validateSelectedEdges(feature, path, edges, faces, issues);
    }

    const operation = "operation" in feature ? (feature.operation ?? "new_body") : undefined;
    const targetBody = "targetBody" in feature ? feature.targetBody : undefined;
    if (operation !== undefined && operation !== "new_body" && targetBody === undefined) {
      addIssue(issues, "missing_target_body", `${path}/targetBody`, `${operation} requires targetBody.`, [feature.id]);
    }
    if (feature.type === "extrude" && feature.extent === "through_all" && operation === "new_body") {
      addIssue(issues, "through_all_requires_target", `${path}/extent`, "through_all requires a target-body operation.", [feature.id]);
    }
    if (targetBody !== undefined && !bodies.has(targetBody)) {
      addIssue(issues, "missing_body", `${path}/targetBody`, `Target body ${quoted(targetBody)} is not available before this feature.`, [feature.id, targetBody]);
    }

    if (feature.resultBody !== undefined && feature.resultBodies !== undefined) {
      addIssue(issues, "conflicting_result_bodies", path, "A feature cannot declare both resultBody and resultBodies.", [feature.id]);
    }
    if (feature.resultBodies !== undefined && operation !== "new_body") {
      addIssue(issues, "multi_body_requires_new_body", `${path}/resultBodies`, "resultBodies is supported only by new_body features.", [feature.id]);
    }
    const outputBodies = feature.resultBodies ?? (feature.resultBody !== undefined ? [feature.resultBody] : targetBody !== undefined ? [targetBody] : []);
    const outputBody = outputBodies.length === 1 ? outputBodies[0] : undefined;
    const explicitRegionKeys = feature.type === "extrude" || feature.type === "revolve"
      ? new Set(feature.profile.kind === "region_set" ? (feature.profile.regions ?? []).map((region) => region.regionKey) : [])
      : new Set<string>();
    for (const body of outputBodies) {
      if (operation === "new_body" && bodies.has(body)) {
        addIssue(issues, "duplicate_body", `${path}/${feature.resultBodies ? "resultBodies" : "resultBody"}`, `New-body feature reuses existing body id ${quoted(body)}.`, [feature.id, body]);
      }
    }

    const currentFaces = new Set<string>();
    const currentEdges = new Set((feature.topology.edges ?? []).map((edge) => edge.id));
    for (const [faceIndex, face] of (feature.topology.faces ?? []).entries()) {
      const facePath = `${path}/topology/faces/${faceIndex}`;
      if (faces.has(face.id) || currentFaces.has(face.id)) {
        addIssue(issues, "duplicate_id", `${facePath}/id`, `Duplicate topology face id ${quoted(face.id)}.`, [feature.id, face.id]);
      }
      const expectedModifierRole = feature.type === "fillet" ? "blend" : feature.type === "chamfer" ? "chamfer" : null;
      if (expectedModifierRole !== null && face.role !== expectedModifierRole) {
        addIssue(issues, "invalid_modifier_face_role", `${facePath}/role`, `${feature.type} feature topology faces must use role ${quoted(expectedModifierRole)}.`, [feature.id, face.id]);
      }
      currentFaces.add(face.id);
      for (const [referenceIndex, reference] of (face.predecessorRefs ?? []).entries()) {
        const modifierPredecessor = feature.type === "fillet" || feature.type === "chamfer";
        if (modifierPredecessor && !feature.edges.includes(reference)) {
          addIssue(issues, "invalid_modifier_predecessor", `${facePath}/predecessorRefs/${referenceIndex}`, `Modifier face predecessor ${quoted(reference)} must be one of the selected edges.`, [feature.id, reference]);
        } else if (modifierPredecessor ? !edges.has(reference) : !faces.has(reference)) {
          addIssue(issues, "missing_predecessor", `${facePath}/predecessorRefs/${referenceIndex}`, `Unknown predecessor ${quoted(reference)}.`, [feature.id, reference]);
        }
      }
      if (face.profileEdge !== undefined && sketchRecord !== undefined) {
        requireEntity(face.profileEdge, profileEntityKinds(feature), `${facePath}/profileEdge`, sketchRecord.entities, issues);
      }
      validateTopologyProvenance(face, facePath, explicitRegionKeys, outputBodies, feature.id, issues);
    }

    for (const [edgeIndex, edge] of (feature.topology.edges ?? []).entries()) {
      const edgePath = `${path}/topology/edges/${edgeIndex}`;
      if (edges.has(edge.id)) {
        addIssue(issues, "duplicate_id", `${edgePath}/id`, `Duplicate topology edge id ${quoted(edge.id)}.`, [feature.id, edge.id]);
      }
      for (const [faceIndex, face] of edge.adjacentFaces.entries()) {
        if (!faces.has(face) && !currentFaces.has(face)) {
          addIssue(issues, "missing_adjacent_face", `${edgePath}/adjacentFaces/${faceIndex}`, `Unknown adjacent face ${quoted(face)}.`, [feature.id, edge.id, face]);
        }
      }
      for (const [referenceIndex, reference] of (edge.predecessorRefs ?? []).entries()) {
        if (!edges.has(reference)) {
          addIssue(issues, "missing_predecessor", `${edgePath}/predecessorRefs/${referenceIndex}`, `Unknown predecessor edge ${quoted(reference)}.`, [feature.id, reference]);
        }
      }
      for (const [peerIndex, peer] of (edge.tangentPeers ?? []).entries()) {
        if (peer === edge.id) {
          addIssue(issues, "self_tangent_peer", `${edgePath}/tangentPeers/${peerIndex}`, "A tangent peer must reference a different edge.", [feature.id, edge.id]);
        } else if (!edges.has(peer) && !currentEdges.has(peer)) {
          addIssue(issues, "missing_tangent_peer", `${edgePath}/tangentPeers/${peerIndex}`, `Unknown tangent peer ${quoted(peer)}.`, [feature.id, edge.id, peer]);
        }
      }
      if (sketchRecord !== undefined && edge.profileEdge !== undefined) {
        requireEntity(edge.profileEdge, profileEntityKinds(feature), `${edgePath}/profileEdge`, sketchRecord.entities, issues);
      }
      if (sketchRecord !== undefined && edge.profileVertex !== undefined) {
        requireEntity(edge.profileVertex, "point", `${edgePath}/profileVertex`, sketchRecord.entities, issues);
      }
      validateTopologyProvenance(edge, edgePath, explicitRegionKeys, outputBodies, feature.id, issues);
      const edgeBody = edge.resultBody ?? outputBody;
      edges.set(edge.id, { feature: feature.id, ...(edgeBody === undefined ? {} : { body: edgeBody }) });
    }

    for (const face of feature.topology.faces ?? []) {
      const faceBody = face.resultBody ?? outputBody;
      faces.set(face.id, { feature: feature.id, ...(faceBody === undefined ? {} : { body: faceBody }) });
    }
    if (feature.type === "extrude" && feature.profile.kind === "closed_loop") {
      validateClosedLoopExtrudeTopology(feature, path, issues);
    }
    for (const body of outputBodies) bodies.add(body);
    featureIds.add(feature.id);
  }
}

function profileEntityKinds(feature: JcadFeature): JcadEntity["type"] | JcadEntity["type"][] {
  if ((feature.type === "extrude" || feature.type === "revolve") && feature.profile.kind === "circle") {
    return "circle";
  }
  if ((feature.type === "extrude" || feature.type === "revolve") && feature.profile.kind === "region_set") {
    return ["line", "circle", "arc"];
  }
  return ["line", "arc"];
}

function validateTopologyProvenance(
  item: { sourceRegion?: string; wireRole?: string; curveDomain?: { start: number; end: number }; resultBody?: string },
  path: string,
  explicitRegionKeys: Set<string>,
  outputBodies: string[],
  featureId: string,
  issues: JcadValidationIssue[],
): void {
  if (item.sourceRegion !== undefined && explicitRegionKeys.size > 0 && !explicitRegionKeys.has(item.sourceRegion)) {
    addIssue(issues, "missing_region", `${path}/sourceRegion`, `Unknown explicit source region ${quoted(item.sourceRegion)}.`, [featureId, item.sourceRegion]);
  }
  if (item.wireRole === "hole" && item.sourceRegion === undefined) {
    addIssue(issues, "missing_region_provenance", `${path}/wireRole`, "Hole topology requires sourceRegion provenance.", [featureId]);
  }
  if (item.curveDomain !== undefined && (!Number.isFinite(item.curveDomain.start) || !Number.isFinite(item.curveDomain.end) || item.curveDomain.start === item.curveDomain.end)) {
    addIssue(issues, "invalid_curve_domain", `${path}/curveDomain`, "Topology curve-domain endpoints must be finite and distinct.", [featureId]);
  }
  if (item.resultBody !== undefined && outputBodies.length > 0 && !outputBodies.includes(item.resultBody)) {
    addIssue(issues, "missing_body", `${path}/resultBody`, `Topology result body ${quoted(item.resultBody)} is not produced by the feature.`, [featureId, item.resultBody]);
  }
}

function validateProfile(feature: Extract<JcadFeature, { type: "extrude" | "revolve" }>, path: string, entities: Map<string, JcadEntity>, issues: JcadValidationIssue[]): void {
  if (feature.profile.kind === "circle") {
    requireEntity(feature.profile.circle, "circle", `${path}/profile/circle`, entities, issues);
    return;
  }
  if (feature.profile.kind === "region_set") {
    for (const [regionIndex, region] of (feature.profile.regions ?? []).entries()) {
      validateProfileWire(region.outer.uses, `${path}/profile/regions/${regionIndex}/outer`, entities, issues);
      for (const [holeIndex, hole] of region.holes.entries()) {
        validateProfileWire(hole.uses, `${path}/profile/regions/${regionIndex}/holes/${holeIndex}`, entities, issues);
      }
    }
    return;
  }
  for (const [index, edge] of feature.profile.edges.entries()) {
    requireEntity(edge, ["line", "arc"], `${path}/profile/edges/${index}`, entities, issues);
  }
}

function validateProfileWire(uses: JcadProfileCurveUse[], path: string, entities: Map<string, JcadEntity>, issues: JcadValidationIssue[]): void {
  for (const [index, use] of uses.entries()) {
    const entity = entities.get(use.entity);
    requireEntity(use.entity, ["line", "circle", "arc"], `${path}/uses/${index}/entity`, entities, issues);
    if (use.domain !== undefined) {
      if (!Number.isFinite(use.domain.start) || !Number.isFinite(use.domain.end) || use.domain.start === use.domain.end) {
        addIssue(issues, "invalid_curve_domain", `${path}/uses/${index}/domain`, "Curve-use domain endpoints must be finite and distinct.", [use.entity]);
      }
      if (entity?.type === "line" && (use.domain.start < 0 || use.domain.end > 1)) {
        addIssue(issues, "invalid_line_domain", `${path}/uses/${index}/domain`, "Line curve-use domains must stay within normalized [0, 1].", [use.entity]);
      }
    }
  }
}

function validateClosedLoopExtrudeTopology(
  feature: Extract<JcadFeature, { type: "extrude" }>,
  path: string,
  issues: JcadValidationIssue[],
): void {
  if (feature.profile.kind !== "closed_loop") return;
  const faces = feature.topology.faces ?? [];
  if (!faces.some((face) => face.role === "start_cap")) {
    addIssue(issues, "missing_start_cap", `${path}/topology/faces`, "Closed-loop extrude topology requires a start_cap face.", [feature.id]);
  }
  if (!faces.some((face) => face.role === "end_cap")) {
    addIssue(issues, "missing_end_cap", `${path}/topology/faces`, "Closed-loop extrude topology requires an end_cap face.", [feature.id]);
  }
  const covered = new Set(
    faces
      .filter((face) => face.role === "side" || face.role === "cut_wall")
      .map((face) => face.profileEdge)
      .filter((edge): edge is string => edge !== undefined),
  );
  for (const edge of feature.profile.edges) {
    if (!covered.has(edge)) {
      addIssue(issues, "missing_profile_face", `${path}/topology/faces`, `Closed-loop extrude topology requires a side or cut_wall face for profile edge ${quoted(edge)}.`, [feature.id, edge]);
    }
  }
}

function validateFacePlaneHistory(
  sketch: JcadSketch,
  path: string,
  featureIds: Set<string>,
  bodies: Set<string>,
  faces: Map<string, { feature: string; body?: string }>,
  issues: JcadValidationIssue[],
): void {
  if (typeof sketch.plane === "string" || sketch.plane.kind !== "face") return;
  const plane = sketch.plane;
  if (!featureIds.has(plane.feature)) {
    addIssue(issues, "forward_plane_reference", path, `Sketch plane feature ${quoted(plane.feature)} must precede the feature using this sketch.`, [sketch.id, plane.feature]);
  }
  if (!bodies.has(plane.body)) {
    addIssue(issues, "missing_body", path, `Sketch plane body ${quoted(plane.body)} is not available at this history point.`, [sketch.id, plane.body]);
  }
  const face = faces.get(plane.face);
  if (plane.provenance?.kind === "generated") {
    if (isTransientFaceReference(plane.face)) {
      addIssue(issues, "unstable_face_reference", path, `Generated sketch plane face ${quoted(plane.face)} must be a stable semantic reference, not a renderer or tessellation id.`, [sketch.id, plane.face]);
    }
  } else if (face === undefined || face.feature !== plane.feature || (face.body !== undefined && face.body !== plane.body)) {
    addIssue(issues, "missing_face", path, `Sketch plane face ${quoted(plane.face)} does not match the declared feature and body.`, [sketch.id, plane.feature, plane.body, plane.face]);
  }
}

function isTransientFaceReference(face: string): boolean {
  return face.startsWith("render:") || /(^|:)face:\d+$/.test(face);
}

function validateSelectedEdges(
  feature: Extract<JcadFeature, { type: "fillet" | "chamfer" }>,
  path: string,
  edges: Map<string, { feature: string; body?: string }>,
  faces: Map<string, { feature: string; body?: string }>,
  issues: JcadValidationIssue[],
): void {
  for (const [index, edge] of feature.edges.entries()) {
    const record = edges.get(edge);
    if (record === undefined) {
      addIssue(issues, "missing_edge", `${path}/edges/${index}`, `Unknown target edge ${quoted(edge)}.`, [feature.id, edge]);
    } else if (record.body !== undefined && record.body !== feature.targetBody) {
      addIssue(issues, "edge_body_mismatch", `${path}/edges/${index}`, `Target edge ${quoted(edge)} does not belong to body ${quoted(feature.targetBody)}.`, [feature.id, edge, feature.targetBody]);
    }
  }
  const provenance = feature.selectionProvenance;
  if (provenance?.seedEdge !== undefined) {
    const seed = edges.get(provenance.seedEdge);
    if (seed === undefined) {
      addIssue(issues, "missing_edge", `${path}/selectionProvenance/seedEdge`, `Unknown seed edge ${quoted(provenance.seedEdge)}.`, [feature.id, provenance.seedEdge]);
    } else if (seed.body !== undefined && seed.body !== feature.targetBody) {
      addIssue(issues, "edge_body_mismatch", `${path}/selectionProvenance/seedEdge`, `Seed edge ${quoted(provenance.seedEdge)} does not belong to body ${quoted(feature.targetBody)}.`, [feature.id, provenance.seedEdge, feature.targetBody]);
    }
  }
  if (provenance?.adjacentFace !== undefined) {
    const adjacentFace = faces.get(provenance.adjacentFace);
    if (adjacentFace === undefined) {
      addIssue(issues, "missing_face", `${path}/selectionProvenance/adjacentFace`, `Unknown adjacent face ${quoted(provenance.adjacentFace)}.`, [feature.id, provenance.adjacentFace]);
    } else if (adjacentFace.body !== undefined && adjacentFace.body !== feature.targetBody) {
      addIssue(issues, "face_body_mismatch", `${path}/selectionProvenance/adjacentFace`, `Adjacent face ${quoted(provenance.adjacentFace)} does not belong to body ${quoted(feature.targetBody)}.`, [feature.id, provenance.adjacentFace, feature.targetBody]);
    }
  }
  if (provenance?.mode === "face_boundary" && provenance.boundaryWires !== undefined) {
    const outerWireCount = provenance.boundaryWires.filter((wire) => wire.role === "outer").length;
    if (outerWireCount !== 1) {
      addIssue(issues, "invalid_boundary_wires", `${path}/selectionProvenance/boundaryWires`, "A face boundary must contain exactly one outer wire.", [feature.id]);
    }
    const selected = new Set(feature.edges);
    const covered = new Set<string>();
    for (const [wireIndex, wire] of provenance.boundaryWires.entries()) {
      for (const [edgeIndex, edge] of wire.edges.entries()) {
        if (!selected.has(edge)) {
          addIssue(issues, "boundary_edge_not_selected", `${path}/selectionProvenance/boundaryWires/${wireIndex}/edges/${edgeIndex}`, `Boundary wire edge ${quoted(edge)} is not in the feature edge selection.`, [feature.id, edge]);
        }
        if (covered.has(edge)) {
          addIssue(issues, "duplicate_boundary_edge", `${path}/selectionProvenance/boundaryWires/${wireIndex}/edges/${edgeIndex}`, `Boundary wire edge ${quoted(edge)} occurs in more than one wire.`, [feature.id, edge]);
        }
        covered.add(edge);
      }
    }
    for (const [edgeIndex, edge] of feature.edges.entries()) {
      if (!covered.has(edge)) {
        addIssue(issues, "boundary_edge_unclassified", `${path}/edges/${edgeIndex}`, `Selected boundary edge ${quoted(edge)} is not classified as an outer or hole wire edge.`, [feature.id, edge]);
      }
    }
  }
  if (feature.type === "chamfer" && feature.referenceFace !== undefined) {
    const referenceFace = faces.get(feature.referenceFace);
    if (referenceFace === undefined) {
      addIssue(issues, "missing_face", `${path}/referenceFace`, `Unknown reference face ${quoted(feature.referenceFace)}.`, [feature.id, feature.referenceFace]);
    } else if (referenceFace.body !== undefined && referenceFace.body !== feature.targetBody) {
      addIssue(issues, "face_body_mismatch", `${path}/referenceFace`, `Reference face ${quoted(feature.referenceFace)} does not belong to body ${quoted(feature.targetBody)}.`, [feature.id, feature.referenceFace, feature.targetBody]);
    }
  }
}

function validateNumberRef(value: JcadNumber, path: string, parameters: Set<string>, issues: JcadValidationIssue[]): void {
  if (typeof value !== "number" && "param" in value && !parameters.has(value.param)) {
    addIssue(issues, "missing_parameter", path, `Unknown parameter ${quoted(value.param)}.`, [value.param]);
  }
}

function requireEntity(
  id: string,
  expected: JcadEntity["type"] | JcadEntity["type"][],
  path: string,
  entities: Map<string, JcadEntity>,
  issues: JcadValidationIssue[],
): void {
  const entity = entities.get(id);
  const expectedTypes = Array.isArray(expected) ? expected : [expected];
  if (entity === undefined) {
    addIssue(issues, "missing_entity", path, `Unknown entity ${quoted(id)}.`, [id]);
  } else if (!expectedTypes.includes(entity.type)) {
    addIssue(issues, "wrong_entity_type", path, `Entity ${quoted(id)} has type ${quoted(entity.type)}; expected ${expectedTypes.map(quoted).join(" or ")}.`, [id]);
  }
}

function requireConstraintEntity(
  id: string,
  expected: JcadEntity["type"] | JcadEntity["type"][],
  path: string,
  entities: Map<string, JcadEntity>,
  issues: JcadValidationIssue[],
): void {
  const entity = entities.get(id);
  const actualType = entity?.type ?? sketchDatumEntityType(id);
  const expectedTypes = Array.isArray(expected) ? expected : [expected];
  if (actualType === undefined) {
    addIssue(issues, "missing_entity", path, `Unknown entity ${quoted(id)}.`, [id]);
  } else if (!expectedTypes.includes(actualType)) {
    addIssue(issues, "wrong_entity_type", path, `Entity ${quoted(id)} has type ${quoted(actualType)}; expected ${expectedTypes.map(quoted).join(" or ")}.`, [id]);
  }
}

function schemaIssue(error: ErrorObject): JcadValidationIssue {
  return {
    stage: "schema",
    code: error.keyword,
    path: error.instancePath || "/",
    message: error.message ?? "Schema validation failed.",
  };
}

function addIssue(issues: JcadValidationIssue[], code: string, path: string, message: string, relatedIds?: string[]): void {
  issues.push({ stage: "reference", code, path, message, ...(relatedIds === undefined ? {} : { relatedIds }) });
}

function quoted(value: string): string {
  return JSON.stringify(value);
}

function escapePointer(value: string): string {
  return value.replaceAll("~", "~0").replaceAll("/", "~1");
}

function isRepairableTopologyIssue(issue: JcadValidationIssue): boolean {
  if (issue.code === "missing_face") return issue.path.endsWith("/sketch");
  return [
    "missing_edge",
    "missing_predecessor",
    "missing_adjacent_face",
    "missing_tangent_peer",
  ].includes(issue.code);
}
