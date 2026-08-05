export type JsonPrimitive = boolean | null | number | string;
export type JsonValue = JsonPrimitive | JsonValue[] | { [key: string]: JsonValue };

export type LengthUnit = "mm" | "cm" | "m" | "in" | "ft";
export type AngleUnit = "deg" | "rad";
export type DatumPlane = "XY" | "YZ" | "XZ";

export interface JcadUnits {
  length: LengthUnit;
  angle: AngleUnit;
}

export interface JcadParameter {
  name?: string;
  value: number;
  unit?: string;
  expression?: string;
}

export type JcadParameterMap = Record<string, JcadParameter>;

export interface JcadParameterRef {
  param: string;
}

export interface JcadExpressionRef {
  expression: string;
}

export type JcadNumber = number | JcadParameterRef | JcadExpressionRef;

export interface JcadMaterialAppearance {
  baseColor?: string;
  metalness?: number;
  roughness?: number;
  opacity?: number;
}

export interface JcadMaterialRef {
  system: "UNS" | "AA" | "EN" | "ISO" | "ASTM" | "SAE" | "AISI" | "custom";
  id: string;
  name?: string;
  specification?: string;
  condition?: string;
  appearance?: JcadMaterialAppearance;
}

export interface JcadPoint3 {
  x: number;
  y: number;
  z: number;
}

export interface JcadPlaneFrame {
  origin: JcadPoint3;
  uAxis: JcadPoint3;
  vAxis: JcadPoint3;
  normal: JcadPoint3;
}

export interface JcadWorldPlaneRef {
  kind: "world";
  name?: string;
  plane: DatumPlane;
  origin?: JcadPoint3;
  offset?: JcadNumber;
}

export interface JcadFacePlaneRef {
  kind: "face";
  name?: string;
  feature: string;
  body: string;
  face: string;
  provenance?: JcadGeneratedFaceProvenance;
  orientation?: "aligned" | "reversed";
  offset?: JcadNumber;
  frame?: JcadPlaneFrame;
}

export interface JcadGeneratedFaceProvenance {
  kind: "generated";
  predecessorRefs?: readonly string[];
}

export type JcadSketchPlane = DatumPlane | JcadWorldPlaneRef | JcadFacePlaneRef;

interface JcadEntityBase {
  id: string;
  name?: string;
  construction?: boolean;
}

export interface JcadPointEntity extends JcadEntityBase {
  type: "point";
  x: number;
  y: number;
}

export interface JcadLineEntity extends JcadEntityBase {
  type: "line";
  p0: string;
  p1: string;
}

export interface JcadCircleEntity extends JcadEntityBase {
  type: "circle";
  center: string;
  r: JcadNumber;
}

export interface JcadArcEntity extends JcadEntityBase {
  type: "arc";
  center: string;
  r: JcadNumber;
  a0: JcadNumber;
  a1: JcadNumber;
}

export type JcadEntity =
  | JcadPointEntity
  | JcadLineEntity
  | JcadCircleEntity
  | JcadArcEntity;

export type JcadConstraint =
  | { type: "coincident"; a: string; b: string }
  | { type: "fixed"; point: string }
  | { type: "horizontal"; line: string }
  | { type: "vertical"; line: string }
  | { type: "distance"; a: string; b: string; d: JcadNumber }
  | { type: "radius"; circle: string; r: JcadNumber }
  | { type: "diameter"; circle: string; d: JcadNumber }
  | { type: "parallel"; a: string; b: string }
  | { type: "perpendicular"; a: string; b: string }
  | { type: "line_coincident"; a: string; b: string }
  | { type: "point_on_line"; point: string; line: string }
  | { type: "point_line_distance"; point: string; line: string; d: JcadNumber }
  | { type: "equal_length"; a: string; b: string }
  | { type: "angle"; a: string; b: string; deg: JcadNumber }
  | { type: "equal_radius"; a: string; b: string }
  | { type: "concentric"; a: string; b: string }
  | { type: "point_on_circle"; point: string; circle: string }
  | { type: "midpoint"; point: string; line: string };

export interface JcadSketch {
  id: string;
  name?: string;
  description?: string;
  plane: JcadSketchPlane;
  parameters?: JcadParameterMap;
  entities: JcadEntity[];
  constraints: JcadConstraint[];
}

export interface JcadClosedLoopProfile {
  kind: "closed_loop";
  edges: string[];
}

export interface JcadCircleProfile {
  kind: "circle";
  circle: string;
}

export interface JcadProfileCurveDomain {
  start: number;
  end: number;
}

export interface JcadProfileCurveUse {
  entity: string;
  orientation: "forward" | "reverse";
  domain?: JcadProfileCurveDomain;
}

export interface JcadProfileWireRef {
  uses: JcadProfileCurveUse[];
}

export interface JcadProfileRegionRef {
  regionKey: string;
  outer: JcadProfileWireRef;
  holes: JcadProfileWireRef[];
}

export interface JcadRegionSetProfile {
  kind: "region_set";
  selection: "all_bounded_regions" | "explicit";
  regions?: JcadProfileRegionRef[];
}

export type JcadProfile = JcadClosedLoopProfile | JcadCircleProfile | JcadRegionSetProfile;

export interface JcadFaceTopology {
  id: string;
  name?: string;
  role?: "start_cap" | "end_cap" | "side" | "cut_wall" | "blend" | "chamfer" | "result" | "unknown";
  profileEdge?: string;
  sourceRegion?: string;
  wireRole?: "outer" | "hole";
  curveDomain?: JcadProfileCurveDomain;
  resultBody?: string;
  predecessorRefs?: string[];
  description?: string;
}

export interface JcadEdgeTopology {
  id: string;
  name?: string;
  role?: "start" | "end" | "lateral" | "circular_start" | "circular_end" | "blend" | "chamfer" | "result" | "unknown";
  profileEdge?: string;
  profileVertex?: string;
  sourceRegion?: string;
  wireRole?: "outer" | "hole";
  curveDomain?: JcadProfileCurveDomain;
  resultBody?: string;
  curveKind?: "line" | "circle" | "arc" | "other";
  adjacentFaces: string[];
  predecessorRefs?: string[];
  tangentPeers?: string[];
  description?: string;
}

export interface JcadFeatureTopology {
  faces?: JcadFaceTopology[];
  edges?: JcadEdgeTopology[];
}

export interface JcadFaceBoundaryWireSelection {
  role: "outer" | "hole";
  edges: string[];
}

export type JcadSelectionProvenance =
  | { mode: "individual" | "tangent_chain"; seedEdge?: string; adjacentFace?: string }
  | {
      mode: "face_boundary";
      seedEdge?: string;
      adjacentFace: string;
      boundaryWires?: JcadFaceBoundaryWireSelection[];
    };

interface JcadFeatureBase {
  id: string;
  name?: string;
  resultBody?: string;
  resultBodies?: string[];
  dependsOn?: string[];
  topology: JcadFeatureTopology;
}

export interface JcadExtrudeFeature extends JcadFeatureBase {
  type: "extrude";
  sketch: string;
  profile: JcadProfile;
  distance: JcadNumber;
  extent?: "distance" | "through_all";
  operation?: "new_body" | "join" | "cut" | "intersect";
  targetBody?: string;
  direction?: "positive" | "negative" | "symmetric";
}

export interface JcadRevolveFeature extends JcadFeatureBase {
  type: "revolve";
  sketch: string;
  profile: JcadProfile;
  axis:
    | { kind: "line"; line: string }
    | { kind: "explicit"; origin: JcadPoint3; direction: JcadPoint3 };
  angle?: JcadNumber;
  extent: "partial" | "full";
  distribution?: "one_sided" | "symmetric";
  reversed?: boolean;
  operation: "new_body" | "join" | "cut" | "intersect";
  targetBody?: string;
}

export interface JcadFilletFeature extends JcadFeatureBase {
  type: "fillet";
  targetBody: string;
  edges: string[];
  radius: JcadNumber;
  dependsOn: string[];
  selectionProvenance?: JcadSelectionProvenance;
}

export interface JcadChamferFeature extends JcadFeatureBase {
  type: "chamfer";
  targetBody: string;
  edges: string[];
  mode: "equal_distance" | "two_distance" | "distance_angle";
  distance: JcadNumber;
  secondDistance?: JcadNumber;
  angle?: JcadNumber;
  referenceFace?: string;
  flip?: boolean;
  dependsOn: string[];
  selectionProvenance?: JcadSelectionProvenance;
}

export type JcadFeature =
  | JcadExtrudeFeature
  | JcadRevolveFeature
  | JcadFilletFeature
  | JcadChamferFeature;

export interface JcadDocument {
  $schema?: string;
  format: "jcad";
  version: "0.1";
  id: string;
  name?: string;
  description?: string;
  metadata?: { [key: string]: JsonValue };
  units: JcadUnits;
  material?: JcadMaterialRef;
  parameters?: JcadParameterMap;
  sketches: JcadSketch[];
  features: JcadFeature[];
  extensions?: { [namespace: string]: JsonValue };
}
