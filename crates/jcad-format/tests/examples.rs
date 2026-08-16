use std::fs;
use std::path::{Path, PathBuf};

use jcad_format::{
    from_slice, from_str, to_canonical_string, to_string, validate, validate_with_options,
    Document, Error, Format, ValidationOptions, Version, SKETCH_ORIGIN_ID, SKETCH_X_AXIS_ID,
    SKETCH_Y_AXIS_ID,
};
use serde_json::{json, Value};

#[test]
fn canonical_examples_decode_and_round_trip() {
    let mut names: Vec<String> = fs::read_dir(examples_dir())
        .unwrap()
        .filter_map(|entry| {
            let path = entry.unwrap().path();
            (path
                .extension()
                .is_some_and(|extension| extension == "jcad"))
            .then(|| path.file_name().unwrap().to_string_lossy().into_owned())
        })
        .collect();
    names.sort();

    let corpus: Value =
        serde_json::from_slice(&fs::read(examples_dir().join("conformance-corpus.json")).unwrap())
            .unwrap();
    let expected: Vec<String> = corpus["examples"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap().to_owned())
        .collect();
    assert_eq!(names, expected);

    for name in names {
        let path = examples_dir().join(name);
        let source = fs::read(&path).unwrap();
        let source_value: Value = serde_json::from_slice(&source).unwrap();
        let document =
            from_slice(&source).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        assert_eq!(document.format, Format::Jcad);
        assert_eq!(document.version, Version::V0_1);

        let encoded = to_string(&document).unwrap();
        assert!(encoded.ends_with('\n'));
        assert_json_equivalent(
            &serde_json::from_str::<Value>(&encoded).unwrap(),
            &source_value,
        );
        let reparsed = from_str(&encoded).unwrap();
        assert_eq!(
            to_canonical_string(&document).unwrap(),
            to_canonical_string(&reparsed).unwrap()
        );
    }
}

#[test]
fn unknown_closed_object_field_is_rejected() {
    let mut value = example_value("00-empty.jcad");
    value["unrecognized"] = json!(true);
    let error = from_str(&serde_json::to_string(&value).unwrap()).unwrap_err();
    assert!(matches!(error, Error::Json(_)));
}

#[test]
fn missing_sketch_reference_is_reported() {
    let mut value = example_value("01-rectangle-extrude.jcad");
    value["features"][0]["sketch"] = json!("missing_sketch");
    let error = from_str(&serde_json::to_string(&value).unwrap()).unwrap_err();
    let Error::Validation(issues) = error else {
        panic!("expected validation error");
    };
    assert!(issues.iter().any(|issue| issue.code == "missing_sketch"));

    let mut shadowed = example_value("01-rectangle-extrude.jcad");
    shadowed["sketches"][0]["parameters"] = json!({ "thickness": { "value": 99 } });
    let error = from_str(&serde_json::to_string(&shadowed).unwrap()).unwrap_err();
    let Error::Validation(issues) = error else {
        panic!("expected validation error");
    };
    assert!(issues
        .iter()
        .any(|issue| issue.code == "parameter_shadowing"));
}

#[test]
fn wrong_entity_type_is_reported() {
    let mut value = example_value("01-rectangle-extrude.jcad");
    value["sketches"][0]["entities"][4]["p0"] = json!("l_bottom");
    let error = from_str(&serde_json::to_string(&value).unwrap()).unwrap_err();
    let Error::Validation(issues) = error else {
        panic!("expected validation error");
    };
    assert!(issues.iter().any(|issue| issue.code == "wrong_entity_type"));
}

#[test]
fn constraints_resolve_implicit_sketch_datums_without_exposing_profile_geometry() {
    let mut value = example_value("01-rectangle-extrude.jcad");
    let constraints = value["sketches"][0]["constraints"].as_array_mut().unwrap();
    constraints.push(json!({ "type": "coincident", "a": "p0", "b": SKETCH_ORIGIN_ID }));
    constraints.push(json!({ "type": "point_on_line", "point": "p1", "line": SKETCH_X_AXIS_ID }));
    constraints.push(
        json!({ "type": "point_line_distance", "point": "p2", "line": SKETCH_Y_AXIS_ID, "d": 40 }),
    );
    let document: Document = serde_json::from_value(value.clone()).unwrap();
    assert!(validate(&document).is_empty());

    let mut wrong_type = value.clone();
    wrong_type["sketches"][0]["constraints"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "type": "coincident", "a": "p0", "b": SKETCH_X_AXIS_ID }));
    let wrong_type: Document = serde_json::from_value(wrong_type).unwrap();
    assert!(validate(&wrong_type)
        .iter()
        .any(|issue| issue.code == "wrong_entity_type"));

    let mut collision = value.clone();
    collision["sketches"][0]["entities"]
        .as_array_mut()
        .unwrap()
        .push(json!({ "id": SKETCH_ORIGIN_ID, "type": "point", "x": 0, "y": 0 }));
    let collision: Document = serde_json::from_value(collision).unwrap();
    assert!(validate(&collision)
        .iter()
        .any(|issue| issue.code == "reserved_entity_id"));

    value["features"][0]["profile"]["edges"][0] = json!(SKETCH_X_AXIS_ID);
    let profile: Document = serde_json::from_value(value).unwrap();
    assert!(validate(&profile)
        .iter()
        .any(|issue| issue.code == "missing_entity"));
}

#[test]
fn repairable_topology_mode_preserves_missing_face_source() {
    let mut value = example_value("03-face-sketch-cut.jcad");
    value["sketches"][1]["plane"]["face"] = json!("missing_face");
    let document: Document = serde_json::from_value(value).unwrap();

    assert!(validate(&document)
        .iter()
        .any(|issue| issue.code == "missing_face" && issue.path.ends_with("/sketch")));
    assert!(validate_with_options(
        &document,
        ValidationOptions {
            repairable_topology: true,
        },
    )
    .is_empty());
}

#[test]
fn generated_semantic_face_provenance_rejects_renderer_face_ids() {
    let mut value = example_value("03-face-sketch-cut.jcad");
    value["sketches"][1]["plane"]["face"] = json!("face_exact_generated_1");
    value["sketches"][1]["plane"]["provenance"] = json!({
        "kind": "generated",
        "predecessorRefs": ["face_plate_end"]
    });
    let document: Document = serde_json::from_value(value.clone()).unwrap();
    assert!(validate(&document).is_empty());

    value["sketches"][1]["plane"]["face"] = json!("body_plate:face:5");
    let unstable: Document = serde_json::from_value(value).unwrap();
    assert!(validate(&unstable)
        .iter()
        .any(|issue| issue.code == "unstable_face_reference"));
}

#[test]
fn canonical_encoding_sorts_object_keys_and_preserves_arrays() {
    let mut first = example_value("01-rectangle-extrude.jcad");
    first["metadata"] = json!({ "z": 1, "a": 2 });
    let document = from_str(&serde_json::to_string(&first).unwrap()).unwrap();
    let canonical = to_canonical_string(&document).unwrap();
    let parsed: Value = serde_json::from_str(&canonical).unwrap();

    assert!(canonical.find("\"a\":2").unwrap() < canonical.find("\"z\":1").unwrap());
    assert_eq!(
        parsed["features"][0]["profile"]["edges"],
        json!(["l_bottom", "l_right", "l_top", "l_left"])
    );

    let mut revolved = example_value("02-two-extrudes.jcad");
    let feature = revolved["features"][1].as_object_mut().unwrap();
    feature.insert("type".into(), json!("revolve"));
    feature.insert("axis".into(), json!({ "kind": "line", "line": "r_left" }));
    feature.insert("angle".into(), json!(180));
    feature.insert("extent".into(), json!("partial"));
    feature.insert("distribution".into(), json!("one_sided"));
    feature.insert("reversed".into(), json!(false));
    feature.remove("distance");
    feature.remove("direction");
    from_str(&serde_json::to_string(&revolved).unwrap()).unwrap();

    revolved["features"][1]["axis"] = json!({
        "kind": "explicit",
        "origin": { "x": 0, "y": 0, "z": 0 },
        "direction": { "x": 0, "y": 1, "z": 0 }
    });
    from_str(&serde_json::to_string(&revolved).unwrap()).unwrap();

    revolved["features"][1]["axis"]["direction"] = json!({ "x": 0, "y": 0, "z": 0 });
    assert!(from_str(&serde_json::to_string(&revolved).unwrap()).is_err());

    let mut modified = example_value("01-rectangle-extrude.jcad");
    modified["features"][0]["topology"]["edges"] = json!([
        {
            "id": "edge_plate_front",
            "curveKind": "line",
            "adjacentFaces": ["face_plate_start", "face_plate_bottom"]
        }
    ]);
    modified["features"].as_array_mut().unwrap().extend([
        json!({
            "id": "feat_round",
            "type": "fillet",
            "targetBody": "body_plate",
            "edges": ["edge_plate_front"],
            "radius": 1,
            "dependsOn": ["feat_base_extrude"],
            "selectionProvenance": {
                "mode": "face_boundary",
                "seedEdge": "edge_plate_front",
                "adjacentFace": "face_plate_start",
                "boundaryWires": [{ "role": "outer", "edges": ["edge_plate_front"] }]
            },
            "topology": {
                "faces": [{
                    "id": "face_round",
                    "role": "blend",
                    "predecessorRefs": ["edge_plate_front"]
                }]
            }
        }),
        json!({
            "id": "feat_bevel",
            "type": "chamfer",
            "targetBody": "body_plate",
            "edges": ["edge_plate_front"],
            "mode": "equal_distance",
            "distance": 0.5,
            "dependsOn": ["feat_round"],
            "topology": {
                "faces": [{
                    "id": "face_bevel",
                    "role": "chamfer",
                    "predecessorRefs": ["edge_plate_front"]
                }]
            }
        }),
    ]);
    from_str(&serde_json::to_string(&modified).unwrap()).unwrap();

    let mut invalid_boundary = modified.clone();
    invalid_boundary["features"][1]["selectionProvenance"]["boundaryWires"] = json!([
        { "role": "outer", "edges": ["edge_plate_front"] },
        { "role": "hole", "edges": ["edge_plate_front"] }
    ]);
    let error = from_str(&serde_json::to_string(&invalid_boundary).unwrap()).unwrap_err();
    let Error::Validation(issues) = error else {
        panic!("expected boundary validation error");
    };
    assert!(issues.iter().any(|issue| issue.code == "duplicate_boundary_edge"));

    let mut missing_lineage = modified;
    missing_lineage["features"][1]["topology"]["faces"][0]["predecessorRefs"] = json!([]);
    let error = from_str(&serde_json::to_string(&missing_lineage).unwrap()).unwrap_err();
    let Error::Validation(issues) = error else {
        panic!("expected validation error");
    };
    assert!(issues
        .iter()
        .any(|issue| issue.code == "invalid_predecessor_count"));
}

#[test]
fn tangent_peer_topology_round_trips_and_rejects_self_reference() {
    let mut value = example_value("01-rectangle-extrude.jcad");
    value["features"][0]["topology"]["edges"] = json!([
        {
            "id": "edge_plate_front",
            "curveKind": "line",
            "adjacentFaces": ["face_plate_start", "face_plate_bottom"],
            "tangentPeers": ["edge_plate_back"]
        },
        {
            "id": "edge_plate_back",
            "curveKind": "line",
            "adjacentFaces": ["face_plate_start", "face_plate_bottom"],
            "tangentPeers": ["edge_plate_front"]
        }
    ]);
    from_str(&serde_json::to_string(&value).unwrap()).unwrap();

    value["features"][0]["topology"]["edges"][0]["tangentPeers"] = json!(["edge_plate_front"]);
    let Error::Validation(issues) = from_str(&serde_json::to_string(&value).unwrap()).unwrap_err()
    else {
        panic!("expected validation error");
    };
    assert!(issues.iter().any(|issue| issue.code == "self_tangent_peer"));
}

fn example_value(name: &str) -> Value {
    serde_json::from_slice(&fs::read(examples_dir().join(name)).unwrap()).unwrap()
}

fn examples_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/parts")
}

fn assert_json_equivalent(actual: &Value, expected: &Value) {
    match (actual, expected) {
        (Value::Number(actual), Value::Number(expected)) => {
            assert_eq!(actual.as_f64(), expected.as_f64());
        }
        (Value::Array(actual), Value::Array(expected)) => {
            assert_eq!(actual.len(), expected.len());
            for (actual, expected) in actual.iter().zip(expected) {
                assert_json_equivalent(actual, expected);
            }
        }
        (Value::Object(actual), Value::Object(expected)) => {
            assert_eq!(
                actual.keys().collect::<Vec<_>>(),
                expected.keys().collect::<Vec<_>>()
            );
            for (key, expected) in expected {
                assert_json_equivalent(&actual[key], expected);
            }
        }
        _ => assert_eq!(actual, expected),
    }
}
