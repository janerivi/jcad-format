use std::collections::{HashMap, HashSet};

use crate::{
    is_reserved_sketch_datum_id, sketch_datum_entity_kind, Constraint, Document, Entity,
    EntityKind, Feature, NumberValue, Operation, Profile, RevolveAxis, RevolveExtent,
    SelectionMode, Sketch, SketchPlane, StructuredPlane, WireRole, SKETCH_ORIGIN_ID,
    SKETCH_X_AXIS_ID, SKETCH_Y_AXIS_ID,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationIssue {
    pub code: &'static str,
    pub path: String,
    pub message: String,
    pub related_ids: Vec<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ValidationOptions {
    pub repairable_topology: bool,
}

pub fn validate(document: &Document) -> Vec<ValidationIssue> {
    validate_with_options(document, ValidationOptions::default())
}

pub fn validate_with_options(
    document: &Document,
    options: ValidationOptions,
) -> Vec<ValidationIssue> {
    let mut issues = Vec::new();
    if document.id.is_empty() {
        issue(
            &mut issues,
            "empty_id",
            "/id",
            "Document id must not be empty.",
            &[],
        );
    }
    let document_parameters: HashSet<&str> = document
        .parameters
        .iter()
        .flat_map(|parameters| parameters.keys().map(String::as_str))
        .collect();
    validate_parameter_map(document.parameters.as_ref(), "/parameters", &mut issues);

    let mut sketches = HashMap::new();
    for (sketch_index, sketch) in document.sketches.iter().enumerate() {
        let path = format!("/sketches/{sketch_index}");
        if sketches.insert(sketch.id.as_str(), sketch).is_some() {
            issue(
                &mut issues,
                "duplicate_id",
                format!("{path}/id"),
                format!("Duplicate sketch id {:?}.", sketch.id),
                &[&sketch.id],
            );
        }
        validate_sketch(sketch, &path, &document_parameters, &mut issues);
    }

    validate_features(document, &sketches, &document_parameters, &mut issues);
    if options.repairable_topology {
        issues.retain(|issue| !is_repairable_topology_issue(issue));
    }
    issues
}

fn is_repairable_topology_issue(issue: &ValidationIssue) -> bool {
    match issue.code {
        "missing_face" => issue.path.ends_with("/sketch"),
        "missing_edge"
        | "missing_predecessor"
        | "missing_adjacent_face"
        | "missing_tangent_peer" => true,
        _ => false,
    }
}

fn validate_parameter_map(
    parameters: Option<&std::collections::BTreeMap<String, crate::Parameter>>,
    path: &str,
    issues: &mut Vec<ValidationIssue>,
) {
    for (name, parameter) in parameters.into_iter().flatten() {
        if name.is_empty() {
            issue(
                issues,
                "empty_parameter",
                path,
                "Parameter keys must not be empty.",
                &[],
            );
        }
        if !parameter.value.is_finite() {
            issue(
                issues,
                "non_finite_number",
                format!("{path}/{}", pointer(name)),
                format!("Parameter {:?} has a non-finite value.", name),
                &[name],
            );
        }
        if parameter.expression.as_deref() == Some("") {
            issue(
                issues,
                "empty_expression",
                format!("{path}/{}/expression", pointer(name)),
                "Expressions must not be empty.",
                &[name],
            );
        }
    }
}

fn validate_sketch(
    sketch: &Sketch,
    path: &str,
    document_parameters: &HashSet<&str>,
    issues: &mut Vec<ValidationIssue>,
) {
    validate_parameter_map(
        sketch.parameters.as_ref(),
        &format!("{path}/parameters"),
        issues,
    );
    for parameter in sketch
        .parameters
        .iter()
        .flat_map(|parameters| parameters.keys())
    {
        if document_parameters.contains(parameter.as_str()) {
            issue(
                issues,
                "parameter_shadowing",
                format!("{path}/parameters/{}", pointer(parameter)),
                format!("Sketch parameter {parameter:?} shadows a document parameter."),
                &[&sketch.id, parameter],
            );
        }
    }
    let parameters: HashSet<&str> = document_parameters
        .iter()
        .copied()
        .chain(
            sketch
                .parameters
                .iter()
                .flat_map(|parameters| parameters.keys().map(String::as_str)),
        )
        .collect();

    match &sketch.plane {
        SketchPlane::Structured(plane) => {
            let offset = match plane.as_ref() {
                StructuredPlane::World { offset, .. } | StructuredPlane::Face { offset, .. } => {
                    offset
                }
            };
            if let Some(value) = offset {
                validate_number(value, &format!("{path}/plane/offset"), &parameters, issues);
            }
        }
        SketchPlane::Datum(_) => {}
    }

    let mut entities = HashMap::new();
    for (entity_index, entity) in sketch.entities.iter().enumerate() {
        let entity_path = format!("{path}/entities/{entity_index}");
        if is_reserved_sketch_datum_id(entity.id()) {
            issue(
                issues,
                "reserved_entity_id",
                format!("{entity_path}/id"),
                format!(
                    "Entity id {:?} is reserved for implicit sketch datum geometry.",
                    entity.id()
                ),
                &[&sketch.id, entity.id()],
            );
        }
        if entities.insert(entity.id(), entity.kind()).is_some() {
            issue(
                issues,
                "duplicate_id",
                format!("{entity_path}/id"),
                format!(
                    "Duplicate entity id {:?} in sketch {:?}.",
                    entity.id(),
                    sketch.id
                ),
                &[&sketch.id, entity.id()],
            );
        }
    }

    for (entity_index, entity) in sketch.entities.iter().enumerate() {
        let entity_path = format!("{path}/entities/{entity_index}");
        match entity {
            Entity::Point { x, y, .. } => {
                finite(*x, &format!("{entity_path}/x"), issues);
                finite(*y, &format!("{entity_path}/y"), issues);
            }
            Entity::Line { p0, p1, .. } => {
                require_entity(
                    p0,
                    &[EntityKind::Point],
                    &format!("{entity_path}/p0"),
                    &entities,
                    issues,
                );
                require_entity(
                    p1,
                    &[EntityKind::Point],
                    &format!("{entity_path}/p1"),
                    &entities,
                    issues,
                );
            }
            Entity::Circle { center, r, .. } => {
                require_entity(
                    center,
                    &[EntityKind::Point],
                    &format!("{entity_path}/center"),
                    &entities,
                    issues,
                );
                validate_number(r, &format!("{entity_path}/r"), &parameters, issues);
            }
            Entity::Arc {
                center, r, a0, a1, ..
            } => {
                require_entity(
                    center,
                    &[EntityKind::Point],
                    &format!("{entity_path}/center"),
                    &entities,
                    issues,
                );
                validate_number(r, &format!("{entity_path}/r"), &parameters, issues);
                validate_number(a0, &format!("{entity_path}/a0"), &parameters, issues);
                validate_number(a1, &format!("{entity_path}/a1"), &parameters, issues);
            }
        }
    }

    for (constraint_index, constraint) in sketch.constraints.iter().enumerate() {
        validate_constraint(
            constraint,
            &format!("{path}/constraints/{constraint_index}"),
            &entities,
            &parameters,
            issues,
        );
    }
}

fn validate_constraint(
    constraint: &Constraint,
    path: &str,
    entities: &HashMap<&str, EntityKind>,
    parameters: &HashSet<&str>,
    issues: &mut Vec<ValidationIssue>,
) {
    let mut constraint_entities = entities.clone();
    for id in [SKETCH_ORIGIN_ID, SKETCH_X_AXIS_ID, SKETCH_Y_AXIS_ID] {
        constraint_entities
            .entry(id)
            .or_insert_with(|| sketch_datum_entity_kind(id).expect("known sketch datum id"));
    }
    let entities = &constraint_entities;

    match constraint {
        Constraint::Coincident { a, b } => {
            require_entity(
                a,
                &[EntityKind::Point],
                &format!("{path}/a"),
                entities,
                issues,
            );
            require_entity(
                b,
                &[EntityKind::Point],
                &format!("{path}/b"),
                entities,
                issues,
            );
        }
        Constraint::Fixed { point } => {
            require_entity(
                point,
                &[EntityKind::Point],
                &format!("{path}/point"),
                entities,
                issues,
            );
        }
        Constraint::Horizontal { line } | Constraint::Vertical { line } => {
            require_entity(
                line,
                &[EntityKind::Line],
                &format!("{path}/line"),
                entities,
                issues,
            );
        }
        Constraint::Distance { a, b, d } => {
            require_entity(
                a,
                &[EntityKind::Point],
                &format!("{path}/a"),
                entities,
                issues,
            );
            require_entity(
                b,
                &[EntityKind::Point],
                &format!("{path}/b"),
                entities,
                issues,
            );
            validate_number(d, &format!("{path}/d"), parameters, issues);
        }
        Constraint::Radius { circle, r } => {
            require_entity(
                circle,
                &[EntityKind::Circle, EntityKind::Arc],
                &format!("{path}/circle"),
                entities,
                issues,
            );
            validate_number(r, &format!("{path}/r"), parameters, issues);
        }
        Constraint::Diameter { circle, d } => {
            require_entity(
                circle,
                &[EntityKind::Circle, EntityKind::Arc],
                &format!("{path}/circle"),
                entities,
                issues,
            );
            validate_number(d, &format!("{path}/d"), parameters, issues);
        }
        Constraint::Parallel { a, b }
        | Constraint::Perpendicular { a, b }
        | Constraint::LineCoincident { a, b }
        | Constraint::EqualLength { a, b } => {
            require_entity(
                a,
                &[EntityKind::Line],
                &format!("{path}/a"),
                entities,
                issues,
            );
            require_entity(
                b,
                &[EntityKind::Line],
                &format!("{path}/b"),
                entities,
                issues,
            );
        }
        Constraint::PointOnLine { point, line } | Constraint::Midpoint { point, line } => {
            require_entity(
                point,
                &[EntityKind::Point],
                &format!("{path}/point"),
                entities,
                issues,
            );
            require_entity(
                line,
                &[EntityKind::Line],
                &format!("{path}/line"),
                entities,
                issues,
            );
        }
        Constraint::PointLineDistance { point, line, d } => {
            require_entity(
                point,
                &[EntityKind::Point],
                &format!("{path}/point"),
                entities,
                issues,
            );
            require_entity(
                line,
                &[EntityKind::Line],
                &format!("{path}/line"),
                entities,
                issues,
            );
            validate_number(d, &format!("{path}/d"), parameters, issues);
        }
        Constraint::Angle { a, b, deg } => {
            require_entity(
                a,
                &[EntityKind::Line],
                &format!("{path}/a"),
                entities,
                issues,
            );
            require_entity(
                b,
                &[EntityKind::Line],
                &format!("{path}/b"),
                entities,
                issues,
            );
            validate_number(deg, &format!("{path}/deg"), parameters, issues);
        }
        Constraint::EqualRadius { a, b } | Constraint::Concentric { a, b } => {
            require_entity(
                a,
                &[EntityKind::Circle, EntityKind::Arc],
                &format!("{path}/a"),
                entities,
                issues,
            );
            require_entity(
                b,
                &[EntityKind::Circle, EntityKind::Arc],
                &format!("{path}/b"),
                entities,
                issues,
            );
        }
        Constraint::PointOnCircle { point, circle } => {
            require_entity(
                point,
                &[EntityKind::Point],
                &format!("{path}/point"),
                entities,
                issues,
            );
            require_entity(
                circle,
                &[EntityKind::Circle, EntityKind::Arc],
                &format!("{path}/circle"),
                entities,
                issues,
            );
        }
    }
}

fn validate_features<'a>(
    document: &'a Document,
    sketches: &HashMap<&'a str, &'a Sketch>,
    document_parameters: &HashSet<&str>,
    issues: &mut Vec<ValidationIssue>,
) {
    let mut feature_ids = HashSet::new();
    let mut bodies = HashSet::new();
    let mut faces: HashMap<&str, (&str, Option<&str>)> = HashMap::new();
    let mut edges: HashMap<&str, (&str, Option<&str>)> = HashMap::new();

    for (feature_index, feature) in document.features.iter().enumerate() {
        let path = format!("/features/{feature_index}");
        let feature_id = feature.id();
        let result_bodies = match feature {
            Feature::Extrude { result_bodies, .. } | Feature::Revolve { result_bodies, .. } => {
                result_bodies.as_deref()
            }
            _ => None,
        };
        if feature_ids.contains(feature_id) {
            issue(
                issues,
                "duplicate_id",
                format!("{path}/id"),
                format!("Duplicate feature id {feature_id:?}."),
                &[feature_id],
            );
        }

        let (
            operation,
            target_body,
            result_body,
            depends_on,
            topology,
            modifier_edges,
            profile_context,
        ) = match feature {
            Feature::Extrude {
                sketch,
                profile,
                distance,
                extent,
                operation,
                target_body,
                result_body,
                depends_on,
                topology,
                ..
            } => {
                validate_number(
                    distance,
                    &format!("{path}/distance"),
                    document_parameters,
                    issues,
                );
                validate_profile_and_plane(
                    sketch,
                    profile,
                    None,
                    &path,
                    sketches,
                    &feature_ids,
                    &bodies,
                    &faces,
                    issues,
                );
                let resolved_operation = operation.unwrap_or(Operation::NewBody);
                if *extent == Some(crate::ExtrudeExtent::ThroughAll)
                    && resolved_operation == Operation::NewBody
                {
                    issue(
                        issues,
                        "through_all_requires_target",
                        format!("{path}/extent"),
                        "through_all requires a target-body operation.",
                        &[feature_id],
                    );
                }
                validate_closed_loop_extrude_topology(profile, topology, &path, feature_id, issues);
                (
                    Some(resolved_operation),
                    target_body.as_deref(),
                    result_body.as_deref(),
                    depends_on.as_deref().unwrap_or(&[]),
                    topology,
                    None,
                    Some((sketch.as_str(), profile)),
                )
            }
            Feature::Revolve {
                sketch,
                profile,
                axis,
                angle,
                extent,
                operation,
                target_body,
                result_body,
                depends_on,
                topology,
                ..
            } => {
                if *extent == RevolveExtent::Partial && angle.is_none() {
                    issue(
                        issues,
                        "missing_angle",
                        format!("{path}/angle"),
                        "Partial revolve requires angle.",
                        &[feature_id],
                    );
                }
                if let Some(value) = angle {
                    validate_number(value, &format!("{path}/angle"), document_parameters, issues);
                }
                let axis_line = match axis {
                    RevolveAxis::Line { line } => Some(line.as_str()),
                    RevolveAxis::Explicit { direction, .. } => {
                        if direction.x == 0.0 && direction.y == 0.0 && direction.z == 0.0 {
                            issue(
                                issues,
                                "zero_axis_direction",
                                format!("{path}/axis/direction"),
                                "Explicit revolve axis direction must be non-zero.",
                                &[feature_id],
                            );
                        }
                        None
                    }
                };
                validate_profile_and_plane(
                    sketch,
                    profile,
                    axis_line,
                    &path,
                    sketches,
                    &feature_ids,
                    &bodies,
                    &faces,
                    issues,
                );
                (
                    Some(*operation),
                    target_body.as_deref(),
                    result_body.as_deref(),
                    depends_on.as_deref().unwrap_or(&[]),
                    topology,
                    None,
                    Some((sketch.as_str(), profile)),
                )
            }
            Feature::Fillet {
                target_body,
                edges: selected_edges,
                radius,
                selection_provenance,
                result_body,
                depends_on,
                topology,
                ..
            } => {
                validate_number(
                    radius,
                    &format!("{path}/radius"),
                    document_parameters,
                    issues,
                );
                validate_selection(
                    selected_edges,
                    selection_provenance.as_ref(),
                    target_body,
                    &path,
                    &edges,
                    &faces,
                    feature_id,
                    issues,
                );
                validate_modifier_face_roles(
                    topology,
                    crate::FaceRole::Blend,
                    "fillet",
                    &path,
                    feature_id,
                    issues,
                );
                (
                    None,
                    Some(target_body.as_str()),
                    result_body.as_deref(),
                    depends_on.as_slice(),
                    topology,
                    Some(selected_edges.as_slice()),
                    None,
                )
            }
            Feature::Chamfer {
                target_body,
                edges: selected_edges,
                mode,
                distance,
                second_distance,
                angle,
                reference_face,
                selection_provenance,
                result_body,
                depends_on,
                topology,
                ..
            } => {
                validate_number(
                    distance,
                    &format!("{path}/distance"),
                    document_parameters,
                    issues,
                );
                match mode {
                    crate::ChamferMode::EqualDistance => {
                        if second_distance.is_some() || angle.is_some() || reference_face.is_some()
                        {
                            issue(
                                issues,
                                "unexpected_chamfer_parameter",
                                path.clone(),
                                "Equal-distance chamfer cannot own asymmetric parameters.",
                                &[feature_id],
                            );
                        }
                    }
                    crate::ChamferMode::TwoDistance => {
                        if let Some(value) = second_distance {
                            validate_number(
                                value,
                                &format!("{path}/secondDistance"),
                                document_parameters,
                                issues,
                            );
                        } else {
                            issue(
                                issues,
                                "missing_second_distance",
                                format!("{path}/secondDistance"),
                                "Two-distance chamfer requires secondDistance.",
                                &[feature_id],
                            );
                        }
                        if reference_face.is_none() {
                            issue(
                                issues,
                                "missing_reference_face",
                                format!("{path}/referenceFace"),
                                "Two-distance chamfer requires referenceFace.",
                                &[feature_id],
                            );
                        }
                        if angle.is_some() {
                            issue(
                                issues,
                                "unexpected_chamfer_parameter",
                                format!("{path}/angle"),
                                "Two-distance chamfer cannot own angle.",
                                &[feature_id],
                            );
                        }
                    }
                    crate::ChamferMode::DistanceAngle => {
                        if let Some(value) = angle {
                            validate_number(
                                value,
                                &format!("{path}/angle"),
                                document_parameters,
                                issues,
                            );
                        } else {
                            issue(
                                issues,
                                "missing_angle",
                                format!("{path}/angle"),
                                "Distance-angle chamfer requires angle.",
                                &[feature_id],
                            );
                        }
                        if reference_face.is_none() {
                            issue(
                                issues,
                                "missing_reference_face",
                                format!("{path}/referenceFace"),
                                "Distance-angle chamfer requires referenceFace.",
                                &[feature_id],
                            );
                        }
                        if second_distance.is_some() {
                            issue(
                                issues,
                                "unexpected_chamfer_parameter",
                                format!("{path}/secondDistance"),
                                "Distance-angle chamfer cannot own secondDistance.",
                                &[feature_id],
                            );
                        }
                    }
                }
                if let Some(face) = reference_face {
                    match faces.get(face.as_str()) {
                        None => issue(
                            issues,
                            "missing_face",
                            format!("{path}/referenceFace"),
                            format!("Unknown reference face {face:?}."),
                            &[feature_id, face],
                        ),
                        Some((_, Some(body))) if *body != target_body => issue(
                            issues,
                            "face_body_mismatch",
                            format!("{path}/referenceFace"),
                            format!(
                                "Reference face {face:?} does not belong to body {target_body:?}."
                            ),
                            &[feature_id, face, target_body],
                        ),
                        _ => {}
                    }
                }
                validate_selection(
                    selected_edges,
                    selection_provenance.as_ref(),
                    target_body,
                    &path,
                    &edges,
                    &faces,
                    feature_id,
                    issues,
                );
                validate_modifier_face_roles(
                    topology,
                    crate::FaceRole::Chamfer,
                    "chamfer",
                    &path,
                    feature_id,
                    issues,
                );
                (
                    None,
                    Some(target_body.as_str()),
                    result_body.as_deref(),
                    depends_on.as_slice(),
                    topology,
                    Some(selected_edges.as_slice()),
                    None,
                )
            }
        };

        validate_unique_list(
            depends_on,
            &format!("{path}/dependsOn"),
            "duplicate_feature_reference",
            issues,
        );
        for (dependency_index, dependency) in depends_on.iter().enumerate() {
            if !feature_ids.contains(dependency.as_str()) || dependency == feature_id {
                issue(
                    issues,
                    "forward_feature_reference",
                    format!("{path}/dependsOn/{dependency_index}"),
                    format!("Feature dependency {dependency:?} must refer to an earlier feature."),
                    &[feature_id, dependency],
                );
            }
        }

        if matches!(
            operation,
            Some(Operation::Join | Operation::Cut | Operation::Intersect)
        ) && target_body.is_none()
        {
            issue(
                issues,
                "missing_target_body",
                format!("{path}/targetBody"),
                "Body-modifying operation requires targetBody.",
                &[feature_id],
            );
        }
        if let Some(target) = target_body {
            if !bodies.contains(target) {
                issue(
                    issues,
                    "missing_body",
                    format!("{path}/targetBody"),
                    format!("Target body {target:?} is not available before this feature."),
                    &[feature_id, target],
                );
            }
        }

        if result_body.is_some() && result_bodies.is_some() {
            issue(
                issues,
                "conflicting_result_bodies",
                path.clone(),
                "A feature cannot declare both resultBody and resultBodies.",
                &[feature_id],
            );
        }
        if result_bodies.is_some() && operation != Some(Operation::NewBody) {
            issue(
                issues,
                "multi_body_requires_new_body",
                format!("{path}/resultBodies"),
                "resultBodies is supported only by new_body features.",
                &[feature_id],
            );
        }
        if let Some(outputs) = result_bodies {
            validate_unique_list(
                outputs,
                &format!("{path}/resultBodies"),
                "duplicate_body",
                issues,
            );
            if outputs.is_empty() {
                issue(
                    issues,
                    "empty_result_bodies",
                    format!("{path}/resultBodies"),
                    "resultBodies must not be empty.",
                    &[feature_id],
                );
            }
        }

        let output_body = if result_bodies.is_some() {
            None
        } else {
            result_body.or(target_body)
        };
        if operation == Some(Operation::NewBody) {
            if let Some(output) = output_body {
                if bodies.contains(output) {
                    issue(
                        issues,
                        "duplicate_body",
                        format!("{path}/resultBody"),
                        format!("New-body feature reuses existing body id {output:?}."),
                        &[feature_id, output],
                    );
                }
            }
        }

        validate_topology(
            topology,
            &path,
            feature_id,
            output_body,
            modifier_edges,
            profile_context,
            sketches,
            &mut faces,
            &mut edges,
            issues,
        );
        if let Some(output) = output_body {
            bodies.insert(output);
        }
        for output in result_bodies.into_iter().flatten() {
            if bodies.contains(output.as_str()) {
                issue(
                    issues,
                    "duplicate_body",
                    format!("{path}/resultBodies"),
                    format!("New-body feature reuses existing body id {output:?}."),
                    &[feature_id, output],
                );
            }
            bodies.insert(output);
        }
        feature_ids.insert(feature_id);
    }
}

#[allow(clippy::too_many_arguments)]
fn validate_profile_and_plane(
    sketch_id: &str,
    profile: &Profile,
    axis_line: Option<&str>,
    path: &str,
    sketches: &HashMap<&str, &Sketch>,
    feature_ids: &HashSet<&str>,
    bodies: &HashSet<&str>,
    faces: &HashMap<&str, (&str, Option<&str>)>,
    issues: &mut Vec<ValidationIssue>,
) {
    let Some(sketch) = sketches.get(sketch_id).copied() else {
        issue(
            issues,
            "missing_sketch",
            format!("{path}/sketch"),
            format!("Unknown sketch id {sketch_id:?}."),
            &[sketch_id],
        );
        return;
    };
    let entities: HashMap<&str, EntityKind> = sketch
        .entities
        .iter()
        .map(|entity| (entity.id(), entity.kind()))
        .collect();
    match profile {
        Profile::ClosedLoop { edges } => {
            if edges.is_empty() {
                issue(
                    issues,
                    "min_items",
                    format!("{path}/profile/edges"),
                    "Closed-loop profile requires at least one edge.",
                    &[],
                );
            }
            for (index, edge) in edges.iter().enumerate() {
                require_entity(
                    edge,
                    &[EntityKind::Line, EntityKind::Arc],
                    &format!("{path}/profile/edges/{index}"),
                    &entities,
                    issues,
                );
            }
        }
        Profile::Circle { circle } => {
            require_entity(
                circle,
                &[EntityKind::Circle],
                &format!("{path}/profile/circle"),
                &entities,
                issues,
            );
        }
        Profile::RegionSet { selection, regions } => {
            if *selection == crate::RegionSelection::Explicit
                && regions.as_ref().is_none_or(Vec::is_empty)
            {
                issue(
                    issues,
                    "empty_region_selection",
                    format!("{path}/profile/regions"),
                    "Explicit region-set profiles require at least one region.",
                    &[],
                );
            }
            if *selection == crate::RegionSelection::AllBoundedRegions && regions.is_some() {
                issue(
                    issues,
                    "unexpected_region_refs",
                    format!("{path}/profile/regions"),
                    "All-bounded-regions profiles must not persist region references.",
                    &[],
                );
            }
            for (region_index, region) in regions.iter().flatten().enumerate() {
                validate_profile_wire(
                    &region.outer,
                    &format!("{path}/profile/regions/{region_index}/outer"),
                    &entities,
                    issues,
                );
                for (hole_index, hole) in region.holes.iter().enumerate() {
                    validate_profile_wire(
                        hole,
                        &format!("{path}/profile/regions/{region_index}/holes/{hole_index}"),
                        &entities,
                        issues,
                    );
                }
            }
        }
    }
    if let Some(axis) = axis_line {
        require_entity(
            axis,
            &[EntityKind::Line],
            &format!("{path}/axis/line"),
            &entities,
            issues,
        );
    }
    if let SketchPlane::Structured(plane) = &sketch.plane {
        let StructuredPlane::Face {
            feature,
            body,
            face,
            provenance,
            ..
        } = plane.as_ref()
        else {
            return;
        };
        if !feature_ids.contains(feature.as_str()) {
            issue(
                issues,
                "forward_plane_reference",
                format!("{path}/sketch"),
                format!(
                    "Sketch plane feature {feature:?} must precede the feature using this sketch."
                ),
                &[sketch_id, feature],
            );
        }
        if !bodies.contains(body.as_str()) {
            issue(
                issues,
                "missing_body",
                format!("{path}/sketch"),
                format!("Sketch plane body {body:?} is unavailable at this history point."),
                &[sketch_id, body],
            );
        }
        let generated = provenance.is_some();
        let matches = generated
            || faces
                .get(face.as_str())
                .is_some_and(|(actual_feature, actual_body)| {
                    *actual_feature == feature && actual_body.is_none_or(|actual| actual == body)
                });
        if generated && is_transient_face_reference(face) {
            issue(
                issues,
                "unstable_face_reference",
                format!("{path}/sketch"),
                format!("Generated sketch plane face {face:?} must be a stable semantic reference."),
                &[sketch_id, face],
            );
        } else if !matches {
            issue(
                issues,
                "missing_face",
                format!("{path}/sketch"),
                format!("Sketch plane face {face:?} does not match its feature and body."),
                &[sketch_id, feature, body, face],
            );
        }
    }
}

fn is_transient_face_reference(face: &str) -> bool {
    if face.starts_with("render:") {
        return true;
    }
    face.rsplit_once(":face:")
        .is_some_and(|(_, suffix)| !suffix.is_empty() && suffix.chars().all(|character| character.is_ascii_digit()))
}

fn validate_profile_wire(
    wire: &crate::ProfileWireRef,
    path: &str,
    entities: &HashMap<&str, EntityKind>,
    issues: &mut Vec<ValidationIssue>,
) {
    for (index, curve_use) in wire.uses.iter().enumerate() {
        require_entity(
            &curve_use.entity,
            &[EntityKind::Line, EntityKind::Circle, EntityKind::Arc],
            &format!("{path}/uses/{index}/entity"),
            entities,
            issues,
        );
        if let Some(domain) = &curve_use.domain {
            if !domain.start.is_finite() || !domain.end.is_finite() || domain.start == domain.end {
                issue(
                    issues,
                    "invalid_curve_domain",
                    format!("{path}/uses/{index}/domain"),
                    "Curve-use domain endpoints must be finite and distinct.",
                    &[&curve_use.entity],
                );
            }
            if entities.get(curve_use.entity.as_str()) == Some(&EntityKind::Line)
                && (domain.start < 0.0 || domain.end > 1.0)
            {
                issue(
                    issues,
                    "invalid_line_domain",
                    format!("{path}/uses/{index}/domain"),
                    "Line curve-use domains must stay within normalized [0, 1].",
                    &[&curve_use.entity],
                );
            }
        }
    }
}

fn validate_selection(
    selected_edges: &[String],
    provenance: Option<&crate::SelectionProvenance>,
    target_body: &str,
    path: &str,
    edges: &HashMap<&str, (&str, Option<&str>)>,
    faces: &HashMap<&str, (&str, Option<&str>)>,
    feature_id: &str,
    issues: &mut Vec<ValidationIssue>,
) {
    if selected_edges.is_empty() {
        issue(
            issues,
            "min_items",
            format!("{path}/edges"),
            "Edge modifier requires at least one edge.",
            &[feature_id],
        );
    }
    validate_unique_list(
        selected_edges,
        &format!("{path}/edges"),
        "duplicate_edge_reference",
        issues,
    );
    for (index, edge) in selected_edges.iter().enumerate() {
        match edges.get(edge.as_str()) {
            None => issue(
                issues,
                "missing_edge",
                format!("{path}/edges/{index}"),
                format!("Unknown target edge {edge:?}."),
                &[feature_id, edge],
            ),
            Some((_, Some(body))) if *body != target_body => issue(
                issues,
                "edge_body_mismatch",
                format!("{path}/edges/{index}"),
                format!("Target edge {edge:?} does not belong to body {target_body:?}."),
                &[feature_id, edge, target_body],
            ),
            _ => {}
        }
    }
    if let Some(provenance) = provenance {
        if provenance.mode == SelectionMode::FaceBoundary && provenance.adjacent_face.is_none() {
            issue(
                issues,
                "missing_adjacent_face",
                format!("{path}/selectionProvenance/adjacentFace"),
                "face_boundary selection requires adjacentFace.",
                &[feature_id],
            );
        }
        if let Some(seed) = &provenance.seed_edge {
            match edges.get(seed.as_str()) {
                None => issue(
                    issues,
                    "missing_edge",
                    format!("{path}/selectionProvenance/seedEdge"),
                    format!("Unknown seed edge {seed:?}."),
                    &[feature_id, seed],
                ),
                Some((_, Some(body))) if *body != target_body => issue(
                    issues,
                    "edge_body_mismatch",
                    format!("{path}/selectionProvenance/seedEdge"),
                    format!("Seed edge {seed:?} does not belong to body {target_body:?}."),
                    &[feature_id, seed, target_body],
                ),
                _ => {}
            }
        }
        if let Some(face) = &provenance.adjacent_face {
            match faces.get(face.as_str()) {
                None => issue(
                    issues,
                    "missing_face",
                    format!("{path}/selectionProvenance/adjacentFace"),
                    format!("Unknown adjacent face {face:?}."),
                    &[feature_id, face],
                ),
                Some((_, Some(body))) if *body != target_body => issue(
                    issues,
                    "face_body_mismatch",
                    format!("{path}/selectionProvenance/adjacentFace"),
                    format!("Adjacent face {face:?} does not belong to body {target_body:?}."),
                    &[feature_id, face, target_body],
                ),
                _ => {}
            }
        }
        if let Some(wires) = &provenance.boundary_wires {
            if provenance.mode != SelectionMode::FaceBoundary {
                issue(
                    issues,
                    "invalid_boundary_mode",
                    format!("{path}/selectionProvenance/boundaryWires"),
                    "boundaryWires requires face_boundary selection mode.",
                    &[feature_id],
                );
            }
            let outer_wire_count = wires.iter().filter(|wire| wire.role == WireRole::Outer).count();
            if outer_wire_count != 1 {
                issue(
                    issues,
                    "invalid_boundary_wires",
                    format!("{path}/selectionProvenance/boundaryWires"),
                    "A face boundary must contain exactly one outer wire.",
                    &[feature_id],
                );
            }
            let selected: HashSet<&str> = selected_edges.iter().map(String::as_str).collect();
            let mut covered = HashSet::new();
            for (wire_index, wire) in wires.iter().enumerate() {
                if wire.edges.is_empty() {
                    issue(
                        issues,
                        "min_items",
                        format!("{path}/selectionProvenance/boundaryWires/{wire_index}/edges"),
                        "Boundary wires require at least one edge.",
                        &[feature_id],
                    );
                }
                for (edge_index, edge) in wire.edges.iter().enumerate() {
                    if !selected.contains(edge.as_str()) {
                        issue(
                            issues,
                            "boundary_edge_not_selected",
                            format!("{path}/selectionProvenance/boundaryWires/{wire_index}/edges/{edge_index}"),
                            format!("Boundary wire edge {edge:?} is not in the feature edge selection."),
                            &[feature_id, edge],
                        );
                    }
                    if !covered.insert(edge.as_str()) {
                        issue(
                            issues,
                            "duplicate_boundary_edge",
                            format!("{path}/selectionProvenance/boundaryWires/{wire_index}/edges/{edge_index}"),
                            format!("Boundary wire edge {edge:?} occurs in more than one wire."),
                            &[feature_id, edge],
                        );
                    }
                }
            }
            for (edge_index, edge) in selected_edges.iter().enumerate() {
                if !covered.contains(edge.as_str()) {
                    issue(
                        issues,
                        "boundary_edge_unclassified",
                        format!("{path}/edges/{edge_index}"),
                        format!("Selected boundary edge {edge:?} is not classified as an outer or hole wire edge."),
                        &[feature_id, edge],
                    );
                }
            }
        }
    }
}

fn validate_topology<'a>(
    topology: &'a crate::FeatureTopology,
    path: &str,
    feature_id: &'a str,
    output_body: Option<&'a str>,
    modifier_edges: Option<&[String]>,
    profile_context: Option<(&str, &Profile)>,
    sketches: &HashMap<&str, &Sketch>,
    faces: &mut HashMap<&'a str, (&'a str, Option<&'a str>)>,
    edges: &mut HashMap<&'a str, (&'a str, Option<&'a str>)>,
    issues: &mut Vec<ValidationIssue>,
) {
    let profile_entities = profile_context.and_then(|(sketch_id, profile)| {
        sketches.get(sketch_id).map(|sketch| {
            let entities = sketch
                .entities
                .iter()
                .map(|entity| (entity.id(), entity.kind()))
                .collect::<HashMap<_, _>>();
            (entities, profile)
        })
    });
    let mut current_faces = HashSet::new();
    for (index, face) in topology.faces.iter().flatten().enumerate() {
        let face_path = format!("{path}/topology/faces/{index}");
        if faces.contains_key(face.id.as_str()) || !current_faces.insert(face.id.as_str()) {
            issue(
                issues,
                "duplicate_id",
                format!("{face_path}/id"),
                format!("Duplicate topology face id {:?}.", face.id),
                &[feature_id, &face.id],
            );
        }
        if matches!(
            face.role,
            Some(crate::FaceRole::Blend | crate::FaceRole::Chamfer)
        ) && !face
            .predecessor_refs
            .as_ref()
            .is_some_and(|references| !references.is_empty())
        {
            issue(
                issues,
                "invalid_predecessor_count",
                format!("{face_path}/predecessorRefs"),
                "Blend and chamfer faces require at least one predecessor.",
                &[feature_id, &face.id],
            );
        }
        for (reference_index, reference) in face.predecessor_refs.iter().flatten().enumerate() {
            if modifier_edges.is_some_and(|selected| !selected.contains(reference)) {
                issue(
                    issues,
                    "invalid_modifier_predecessor",
                    format!("{face_path}/predecessorRefs/{reference_index}"),
                    format!("Modifier face predecessor {reference:?} must be one of the selected edges."),
                    &[feature_id, reference],
                );
            } else if modifier_edges.is_some() && !edges.contains_key(reference.as_str())
                || modifier_edges.is_none() && !faces.contains_key(reference.as_str())
            {
                issue(
                    issues,
                    "missing_predecessor",
                    format!("{face_path}/predecessorRefs/{reference_index}"),
                    format!("Unknown predecessor {reference:?}."),
                    &[feature_id, reference],
                );
            }
        }
        if let (Some(profile_edge), Some((entities, profile))) =
            (face.profile_edge.as_deref(), profile_entities.as_ref())
        {
            require_entity(
                profile_edge,
                profile_entity_kinds(profile),
                &format!("{face_path}/profileEdge"),
                entities,
                issues,
            );
        }
    }

    let current_edges: HashSet<&str> = topology
        .edges
        .iter()
        .flatten()
        .map(|edge| edge.id.as_str())
        .collect();
    for (index, edge) in topology.edges.iter().flatten().enumerate() {
        let edge_path = format!("{path}/topology/edges/{index}");
        if edges.contains_key(edge.id.as_str()) {
            issue(
                issues,
                "duplicate_id",
                format!("{edge_path}/id"),
                format!("Duplicate topology edge id {:?}.", edge.id),
                &[feature_id, &edge.id],
            );
        }
        if !(1..=2).contains(&edge.adjacent_faces.len()) {
            issue(
                issues,
                "invalid_adjacent_face_count",
                format!("{edge_path}/adjacentFaces"),
                "Topology edge requires one or two adjacent faces.",
                &[feature_id, &edge.id],
            );
        }
        validate_unique_list(
            &edge.adjacent_faces,
            &format!("{edge_path}/adjacentFaces"),
            "duplicate_face_reference",
            issues,
        );
        for (face_index, face) in edge.adjacent_faces.iter().enumerate() {
            if !faces.contains_key(face.as_str()) && !current_faces.contains(face.as_str()) {
                issue(
                    issues,
                    "missing_adjacent_face",
                    format!("{edge_path}/adjacentFaces/{face_index}"),
                    format!("Unknown adjacent face {face:?}."),
                    &[feature_id, &edge.id, face],
                );
            }
        }
        for (reference_index, reference) in edge.predecessor_refs.iter().flatten().enumerate() {
            if !edges.contains_key(reference.as_str()) {
                issue(
                    issues,
                    "missing_predecessor",
                    format!("{edge_path}/predecessorRefs/{reference_index}"),
                    format!("Unknown predecessor edge {reference:?}."),
                    &[feature_id, reference],
                );
            }
        }
        for (peer_index, peer) in edge.tangent_peers.iter().flatten().enumerate() {
            if peer == &edge.id {
                issue(
                    issues,
                    "self_tangent_peer",
                    format!("{edge_path}/tangentPeers/{peer_index}"),
                    "A tangent peer must reference a different edge.",
                    &[feature_id, &edge.id],
                );
            } else if !edges.contains_key(peer.as_str()) && !current_edges.contains(peer.as_str()) {
                issue(
                    issues,
                    "missing_tangent_peer",
                    format!("{edge_path}/tangentPeers/{peer_index}"),
                    format!("Unknown tangent peer {peer:?}."),
                    &[feature_id, &edge.id, peer],
                );
            }
        }
        if let Some((entities, profile)) = profile_entities.as_ref() {
            if let Some(profile_edge) = edge.profile_edge.as_deref() {
                require_entity(
                    profile_edge,
                    profile_entity_kinds(profile),
                    &format!("{edge_path}/profileEdge"),
                    entities,
                    issues,
                );
            }
            if let Some(profile_vertex) = edge.profile_vertex.as_deref() {
                require_entity(
                    profile_vertex,
                    &[EntityKind::Point],
                    &format!("{edge_path}/profileVertex"),
                    entities,
                    issues,
                );
            }
        }
        edges.insert(edge.id.as_str(), (feature_id, output_body));
    }

    for face in topology.faces.iter().flatten() {
        faces.insert(face.id.as_str(), (feature_id, output_body));
    }
}

fn profile_entity_kinds(profile: &Profile) -> &'static [EntityKind] {
    match profile {
        Profile::Circle { .. } => &[EntityKind::Circle],
        Profile::ClosedLoop { .. } => &[EntityKind::Line, EntityKind::Arc],
        Profile::RegionSet { .. } => &[EntityKind::Line, EntityKind::Circle, EntityKind::Arc],
    }
}

fn validate_closed_loop_extrude_topology(
    profile: &Profile,
    topology: &crate::FeatureTopology,
    path: &str,
    feature_id: &str,
    issues: &mut Vec<ValidationIssue>,
) {
    let Profile::ClosedLoop { edges } = profile else {
        return;
    };
    let faces: &[crate::FaceTopology] = topology.faces.as_deref().unwrap_or(&[]);
    if !faces
        .iter()
        .any(|face| face.role == Some(crate::FaceRole::StartCap))
    {
        issue(
            issues,
            "missing_start_cap",
            format!("{path}/topology/faces"),
            "Closed-loop extrude topology requires a start_cap face.",
            &[feature_id],
        );
    }
    if !faces
        .iter()
        .any(|face| face.role == Some(crate::FaceRole::EndCap))
    {
        issue(
            issues,
            "missing_end_cap",
            format!("{path}/topology/faces"),
            "Closed-loop extrude topology requires an end_cap face.",
            &[feature_id],
        );
    }
    for edge in edges {
        let covered = faces.iter().any(|face| {
            matches!(
                face.role,
                Some(crate::FaceRole::Side | crate::FaceRole::CutWall)
            ) && face.profile_edge.as_deref() == Some(edge.as_str())
        });
        if !covered {
            issue(
                issues,
                "missing_profile_face",
                format!("{path}/topology/faces"),
                format!("Closed-loop extrude topology requires a side or cut_wall face for profile edge {edge:?}."),
                &[feature_id, edge],
            );
        }
    }
}

fn validate_modifier_face_roles(
    topology: &crate::FeatureTopology,
    expected: crate::FaceRole,
    modifier: &str,
    path: &str,
    feature_id: &str,
    issues: &mut Vec<ValidationIssue>,
) {
    for (index, face) in topology.faces.iter().flatten().enumerate() {
        if face.role != Some(expected) {
            issue(
                issues,
                "invalid_modifier_face_role",
                format!("{path}/topology/faces/{index}/role"),
                format!("{modifier} feature topology faces use the wrong role."),
                &[feature_id, &face.id],
            );
        }
    }
}

fn validate_number(
    value: &NumberValue,
    path: &str,
    parameters: &HashSet<&str>,
    issues: &mut Vec<ValidationIssue>,
) {
    match value {
        NumberValue::Number(value) => finite(*value, path, issues),
        NumberValue::Parameter(reference) if !parameters.contains(reference.param.as_str()) => {
            issue(
                issues,
                "missing_parameter",
                path,
                format!("Unknown parameter {:?}.", reference.param),
                &[&reference.param],
            );
        }
        NumberValue::Expression(reference) if reference.expression.is_empty() => {
            issue(
                issues,
                "empty_expression",
                path,
                "Expressions must not be empty.",
                &[],
            );
        }
        NumberValue::Parameter(_) | NumberValue::Expression(_) => {}
    }
}

fn require_entity(
    id: &str,
    expected: &[EntityKind],
    path: &str,
    entities: &HashMap<&str, EntityKind>,
    issues: &mut Vec<ValidationIssue>,
) {
    match entities.get(id) {
        None => issue(
            issues,
            "missing_entity",
            path,
            format!("Unknown entity {id:?}."),
            &[id],
        ),
        Some(kind) if !expected.contains(kind) => issue(
            issues,
            "wrong_entity_type",
            path,
            format!("Entity {id:?} has type {kind:?}; expected {expected:?}."),
            &[id],
        ),
        Some(_) => {}
    }
}

fn validate_unique_list(
    values: &[String],
    path: &str,
    code: &'static str,
    issues: &mut Vec<ValidationIssue>,
) {
    let mut seen = HashSet::new();
    for (index, value) in values.iter().enumerate() {
        if !seen.insert(value.as_str()) {
            issue(
                issues,
                code,
                format!("{path}/{index}"),
                format!("Duplicate reference {value:?}."),
                &[value],
            );
        }
    }
}

fn finite(value: f64, path: &str, issues: &mut Vec<ValidationIssue>) {
    if !value.is_finite() {
        issue(
            issues,
            "non_finite_number",
            path,
            "Number must be finite.",
            &[],
        );
    }
}

fn issue(
    issues: &mut Vec<ValidationIssue>,
    code: &'static str,
    path: impl Into<String>,
    message: impl Into<String>,
    related_ids: &[&str],
) {
    issues.push(ValidationIssue {
        code,
        path: path.into(),
        message: message.into(),
        related_ids: related_ids
            .iter()
            .map(|value| (*value).to_owned())
            .collect(),
    });
}

fn pointer(value: &str) -> String {
    value.replace('~', "~0").replace('/', "~1")
}
