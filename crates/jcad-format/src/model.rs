use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Document {
    #[serde(rename = "$schema", default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    pub format: Format,
    pub version: Version,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metadata: Option<BTreeMap<String, Value>>,
    pub units: Units,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<MaterialRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<BTreeMap<String, Parameter>>,
    pub sketches: Vec<Sketch>,
    pub features: Vec<Feature>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extensions: Option<BTreeMap<String, Value>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Format {
    #[serde(rename = "jcad")]
    Jcad,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Version {
    #[serde(rename = "0.1")]
    V0_1,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Units {
    pub length: LengthUnit,
    pub angle: AngleUnit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LengthUnit {
    Mm,
    Cm,
    M,
    In,
    Ft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AngleUnit {
    Deg,
    Rad,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub value: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expression: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum NumberValue {
    Number(f64),
    Parameter(ParameterRef),
    Expression(ExpressionRef),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParameterRef {
    pub param: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExpressionRef {
    pub expression: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialRef {
    pub system: MaterialSystem,
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub specification: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<MaterialAppearance>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaterialSystem {
    #[serde(rename = "UNS")]
    Uns,
    #[serde(rename = "AA")]
    Aa,
    #[serde(rename = "EN")]
    En,
    #[serde(rename = "ISO")]
    Iso,
    #[serde(rename = "ASTM")]
    Astm,
    #[serde(rename = "SAE")]
    Sae,
    #[serde(rename = "AISI")]
    Aisi,
    #[serde(rename = "custom")]
    Custom,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MaterialAppearance {
    #[serde(rename = "baseColor", default, skip_serializing_if = "Option::is_none")]
    pub base_color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metalness: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roughness: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opacity: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sketch {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub plane: SketchPlane,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<BTreeMap<String, Parameter>>,
    pub entities: Vec<Entity>,
    pub constraints: Vec<Constraint>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SketchPlane {
    Datum(DatumPlane),
    Structured(Box<StructuredPlane>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DatumPlane {
    #[serde(rename = "XY")]
    Xy,
    #[serde(rename = "YZ")]
    Yz,
    #[serde(rename = "XZ")]
    Xz,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum StructuredPlane {
    World {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        plane: DatumPlane,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        origin: Option<Point3>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        offset: Option<NumberValue>,
    },
    Face {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        feature: String,
        body: String,
        face: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        provenance: Option<GeneratedFaceProvenance>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        orientation: Option<PlaneOrientation>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        offset: Option<NumberValue>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        frame: Option<PlaneFrame>,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum GeneratedFaceProvenance {
    Generated {
        #[serde(
            rename = "predecessorRefs",
            default,
            skip_serializing_if = "Vec::is_empty"
        )]
        predecessor_refs: Vec<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaneOrientation {
    Aligned,
    Reversed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Point3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaneFrame {
    pub origin: Point3,
    #[serde(rename = "uAxis")]
    pub u_axis: Point3,
    #[serde(rename = "vAxis")]
    pub v_axis: Point3,
    pub normal: Point3,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Entity {
    Point {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        x: f64,
        y: f64,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        construction: Option<bool>,
    },
    Line {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        p0: String,
        p1: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        construction: Option<bool>,
    },
    Circle {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        center: String,
        r: NumberValue,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        construction: Option<bool>,
    },
    Arc {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        center: String,
        r: NumberValue,
        a0: NumberValue,
        a1: NumberValue,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        construction: Option<bool>,
    },
}

impl Entity {
    pub fn id(&self) -> &str {
        match self {
            Self::Point { id, .. }
            | Self::Line { id, .. }
            | Self::Circle { id, .. }
            | Self::Arc { id, .. } => id,
        }
    }

    pub fn kind(&self) -> EntityKind {
        match self {
            Self::Point { .. } => EntityKind::Point,
            Self::Line { .. } => EntityKind::Line,
            Self::Circle { .. } => EntityKind::Circle,
            Self::Arc { .. } => EntityKind::Arc,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntityKind {
    Point,
    Line,
    Circle,
    Arc,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Constraint {
    Coincident {
        a: String,
        b: String,
    },
    Fixed {
        point: String,
    },
    Horizontal {
        line: String,
    },
    Vertical {
        line: String,
    },
    Distance {
        a: String,
        b: String,
        d: NumberValue,
    },
    Radius {
        circle: String,
        r: NumberValue,
    },
    Diameter {
        circle: String,
        d: NumberValue,
    },
    Parallel {
        a: String,
        b: String,
    },
    Perpendicular {
        a: String,
        b: String,
    },
    LineCoincident {
        a: String,
        b: String,
    },
    PointOnLine {
        point: String,
        line: String,
    },
    PointLineDistance {
        point: String,
        line: String,
        d: NumberValue,
    },
    EqualLength {
        a: String,
        b: String,
    },
    Angle {
        a: String,
        b: String,
        deg: NumberValue,
    },
    EqualRadius {
        a: String,
        b: String,
    },
    Concentric {
        a: String,
        b: String,
    },
    PointOnCircle {
        point: String,
        circle: String,
    },
    Midpoint {
        point: String,
        line: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Profile {
    ClosedLoop {
        edges: Vec<String>,
    },
    Circle {
        circle: String,
    },
    RegionSet {
        selection: RegionSelection,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        regions: Option<Vec<ProfileRegionRef>>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RegionSelection {
    AllBoundedRegions,
    Explicit,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileRegionRef {
    #[serde(rename = "regionKey")]
    pub region_key: String,
    pub outer: ProfileWireRef,
    pub holes: Vec<ProfileWireRef>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileWireRef {
    pub uses: Vec<ProfileCurveUse>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileCurveUse {
    pub entity: String,
    pub orientation: CurveUseOrientation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<ProfileCurveDomain>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CurveUseOrientation {
    Forward,
    Reverse,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileCurveDomain {
    pub start: f64,
    pub end: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Feature {
    Extrude {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        sketch: String,
        profile: Profile,
        distance: NumberValue,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        extent: Option<ExtrudeExtent>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        operation: Option<Operation>,
        #[serde(
            rename = "targetBody",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        target_body: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        direction: Option<ExtrudeDirection>,
        #[serde(
            rename = "resultBody",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        result_body: Option<String>,
        #[serde(
            rename = "resultBodies",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        result_bodies: Option<Vec<String>>,
        #[serde(rename = "dependsOn", default, skip_serializing_if = "Option::is_none")]
        depends_on: Option<Vec<String>>,
        topology: FeatureTopology,
    },
    Revolve {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        sketch: String,
        profile: Profile,
        axis: RevolveAxis,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        angle: Option<NumberValue>,
        extent: RevolveExtent,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        distribution: Option<RevolveDistribution>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reversed: Option<bool>,
        operation: Operation,
        #[serde(
            rename = "targetBody",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        target_body: Option<String>,
        #[serde(
            rename = "resultBody",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        result_body: Option<String>,
        #[serde(
            rename = "resultBodies",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        result_bodies: Option<Vec<String>>,
        #[serde(rename = "dependsOn", default, skip_serializing_if = "Option::is_none")]
        depends_on: Option<Vec<String>>,
        topology: FeatureTopology,
    },
    Fillet {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(rename = "targetBody")]
        target_body: String,
        edges: Vec<String>,
        radius: NumberValue,
        #[serde(
            rename = "selectionProvenance",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        selection_provenance: Option<SelectionProvenance>,
        #[serde(
            rename = "resultBody",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        result_body: Option<String>,
        #[serde(rename = "dependsOn")]
        depends_on: Vec<String>,
        topology: FeatureTopology,
    },
    Chamfer {
        id: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        #[serde(rename = "targetBody")]
        target_body: String,
        edges: Vec<String>,
        mode: ChamferMode,
        distance: NumberValue,
        #[serde(
            rename = "secondDistance",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        second_distance: Option<NumberValue>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        angle: Option<NumberValue>,
        #[serde(
            rename = "referenceFace",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        reference_face: Option<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        flip: Option<bool>,
        #[serde(
            rename = "selectionProvenance",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        selection_provenance: Option<SelectionProvenance>,
        #[serde(
            rename = "resultBody",
            default,
            skip_serializing_if = "Option::is_none"
        )]
        result_body: Option<String>,
        #[serde(rename = "dependsOn")]
        depends_on: Vec<String>,
        topology: FeatureTopology,
    },
}

impl Feature {
    pub fn id(&self) -> &str {
        match self {
            Self::Extrude { id, .. }
            | Self::Revolve { id, .. }
            | Self::Fillet { id, .. }
            | Self::Chamfer { id, .. } => id,
        }
    }

    pub fn topology(&self) -> &FeatureTopology {
        match self {
            Self::Extrude { topology, .. }
            | Self::Revolve { topology, .. }
            | Self::Fillet { topology, .. }
            | Self::Chamfer { topology, .. } => topology,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Operation {
    NewBody,
    Join,
    Cut,
    Intersect,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtrudeExtent {
    Distance,
    ThroughAll,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtrudeDirection {
    Positive,
    Negative,
    Symmetric,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RevolveExtent {
    Partial,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RevolveDistribution {
    OneSided,
    Symmetric,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChamferMode {
    EqualDistance,
    TwoDistance,
    DistanceAngle,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum RevolveAxis {
    Line { line: String },
    Explicit { origin: Point3, direction: Point3 },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelectionProvenance {
    pub mode: SelectionMode,
    #[serde(rename = "seedEdge", default, skip_serializing_if = "Option::is_none")]
    pub seed_edge: Option<String>,
    #[serde(
        rename = "adjacentFace",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub adjacent_face: Option<String>,
    #[serde(
        rename = "boundaryWires",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub boundary_wires: Option<Vec<FaceBoundaryWireSelection>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaceBoundaryWireSelection {
    pub role: WireRole,
    pub edges: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectionMode {
    Individual,
    FaceBoundary,
    TangentChain,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeatureTopology {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub faces: Option<Vec<FaceTopology>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edges: Option<Vec<EdgeTopology>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FaceTopology {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<FaceRole>,
    #[serde(
        rename = "profileEdge",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub profile_edge: Option<String>,
    #[serde(
        rename = "sourceRegion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub source_region: Option<String>,
    #[serde(rename = "wireRole", default, skip_serializing_if = "Option::is_none")]
    pub wire_role: Option<WireRole>,
    #[serde(
        rename = "curveDomain",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub curve_domain: Option<ProfileCurveDomain>,
    #[serde(
        rename = "resultBody",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub result_body: Option<String>,
    #[serde(
        rename = "predecessorRefs",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub predecessor_refs: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FaceRole {
    StartCap,
    EndCap,
    Side,
    CutWall,
    Blend,
    Chamfer,
    Result,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EdgeTopology {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<EdgeRole>,
    #[serde(
        rename = "profileEdge",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub profile_edge: Option<String>,
    #[serde(
        rename = "profileVertex",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub profile_vertex: Option<String>,
    #[serde(
        rename = "sourceRegion",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub source_region: Option<String>,
    #[serde(rename = "wireRole", default, skip_serializing_if = "Option::is_none")]
    pub wire_role: Option<WireRole>,
    #[serde(
        rename = "curveDomain",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub curve_domain: Option<ProfileCurveDomain>,
    #[serde(
        rename = "resultBody",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub result_body: Option<String>,
    #[serde(rename = "curveKind", default, skip_serializing_if = "Option::is_none")]
    pub curve_kind: Option<CurveKind>,
    #[serde(rename = "adjacentFaces")]
    pub adjacent_faces: Vec<String>,
    #[serde(
        rename = "predecessorRefs",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub predecessor_refs: Option<Vec<String>>,
    #[serde(
        rename = "tangentPeers",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub tangent_peers: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EdgeRole {
    Start,
    End,
    Lateral,
    CircularStart,
    CircularEnd,
    Blend,
    Chamfer,
    Result,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CurveKind {
    Line,
    Circle,
    Arc,
    Other,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WireRole {
    Outer,
    Hole,
}
