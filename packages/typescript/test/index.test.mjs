import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  JCAD_FORMAT,
  JCAD_VERSION,
  JcadError,
  SKETCH_ORIGIN_ID,
  SKETCH_X_AXIS_ID,
  SKETCH_Y_AXIS_ID,
  canonicalizeJcad,
  decodeJcad,
  encodeJcad,
  parseJcadJson,
  validateJcad,
  validateJcadReferences,
  validateJcadSchema,
} from "../dist/index.js";

const packageRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const examplesRoot = path.resolve(packageRoot, "../../examples/parts");

test("all canonical examples decode and round-trip", async () => {
  const names = (await readdir(examplesRoot)).filter((name) => name.endsWith(".jcad")).sort();
  const corpus = JSON.parse(await readFile(path.join(examplesRoot, "conformance-corpus.json"), "utf8"));
  assert.deepEqual(names, corpus.examples);

  for (const name of names) {
    const source = await readFile(path.join(examplesRoot, name));
    const document = decodeJcad(source);
    assert.equal(document.format, JCAD_FORMAT);
    assert.equal(document.version, JCAD_VERSION);

    const encoded = encodeJcad(document);
    const reparsed = parseJcadJson(encoded);
    assert.equal(encoded.endsWith("\n"), true);
    assert.equal(canonicalizeJcad(reparsed), canonicalizeJcad(document));
  }
});

test("schema and reference validation remain separate", async () => {
  const document = await example("01-rectangle-extrude.jcad");
  document.features[0].sketch = "missing_sketch";

  assert.equal(validateJcadSchema(document).valid, true);
  const references = validateJcadReferences(document);
  assert.equal(references.valid, false);
  assert.equal(references.issues.some((issue) => issue.code === "missing_sketch"), true);
  assert.equal(validateJcad(document, { references: false }).valid, true);

  const shadowed = await example("01-rectangle-extrude.jcad");
  shadowed.sketches[0].parameters = { thickness: { value: 99 } };
  assert.equal(
    validateJcad(shadowed).issues.some((issue) => issue.code === "parameter_shadowing"),
    true,
  );
});

test("typed entity references are checked", async () => {
  const document = await example("01-rectangle-extrude.jcad");
  document.sketches[0].entities[4].p0 = "l_bottom";

  const result = validateJcad(document);
  assert.equal(result.valid, false);
  assert.equal(result.issues.some((issue) => issue.code === "wrong_entity_type"), true);
});

test("constraints resolve implicit sketch origin and axes without exposing them as profile geometry", async () => {
  const document = await example("01-rectangle-extrude.jcad");
  document.sketches[0].constraints.push(
    { type: "coincident", a: "p0", b: SKETCH_ORIGIN_ID },
    { type: "point_on_line", point: "p1", line: SKETCH_X_AXIS_ID },
    { type: "point_line_distance", point: "p2", line: SKETCH_Y_AXIS_ID, d: 40 },
  );
  assert.equal(validateJcad(document).valid, true);

  const wrongType = structuredClone(document);
  wrongType.sketches[0].constraints.push({ type: "coincident", a: "p0", b: SKETCH_X_AXIS_ID });
  assert.equal(validateJcad(wrongType).issues.some((issue) => issue.code === "wrong_entity_type"), true);

  const collision = structuredClone(document);
  collision.sketches[0].entities.push({ id: SKETCH_ORIGIN_ID, type: "point", x: 0, y: 0 });
  assert.equal(validateJcad(collision).issues.some((issue) => issue.code === "reserved_entity_id"), true);

  const profile = structuredClone(document);
  profile.features[0].profile.edges[0] = SKETCH_X_AXIS_ID;
  assert.equal(validateJcad(profile).issues.some((issue) => issue.code === "missing_entity"), true);
});

test("closed schema objects reject unknown fields", async () => {
  const document = await example("00-empty.jcad");
  document.unrecognized = true;

  const result = validateJcadSchema(document);
  assert.equal(result.valid, false);
  assert.equal(result.issues.some((issue) => issue.code === "additionalProperties"), true);
});

test("syntax errors use structured diagnostics", () => {
  assert.throws(
    () => parseJcadJson('{"format":"jcad"'),
    (error) => error instanceof JcadError && error.issues[0]?.stage === "syntax",
  );
});

test("encoding is deterministic and preserves array order", async () => {
  const document = await example("01-rectangle-extrude.jcad");
  document.metadata = { z: 1, a: 2 };
  const first = encodeJcad(document);
  document.metadata = { a: 2, z: 1 };
  const second = encodeJcad(document);

  assert.equal(first, second);
  assert.deepEqual(JSON.parse(first).features[0].profile.edges, ["l_bottom", "l_right", "l_top", "l_left"]);

  const revolved = await example("02-two-extrudes.jcad");
  const revolve = revolved.features[1];
  revolve.type = "revolve";
  revolve.axis = { kind: "line", line: "r_left" };
  revolve.angle = 180;
  revolve.extent = "partial";
  revolve.distribution = "one_sided";
  revolve.reversed = false;
  delete revolve.distance;
  delete revolve.direction;
  assert.equal(validateJcad(revolved).valid, true);

  revolve.axis = {
    kind: "explicit",
    origin: { x: 0, y: 0, z: 0 },
    direction: { x: 0, y: 1, z: 0 },
  };
  assert.equal(validateJcad(revolved).valid, true);

  revolve.axis.direction = { x: 0, y: 0, z: 0 };
  const zeroAxis = validateJcad(revolved);
  assert.equal(zeroAxis.valid, false);
  assert.equal(zeroAxis.issues.some((issue) => issue.code === "zero_axis_direction"), true);

  const modified = await example("01-rectangle-extrude.jcad");
  modified.features[0].topology.edges = [
    {
      id: "edge_plate_front",
      curveKind: "line",
      adjacentFaces: ["face_plate_start", "face_plate_bottom"],
    },
  ];
  modified.features.push(
    {
      id: "feat_round",
      type: "fillet",
      targetBody: "body_plate",
      edges: ["edge_plate_front"],
      radius: 1,
      dependsOn: ["feat_base_extrude"],
      topology: {
        faces: [
          {
            id: "face_round",
            role: "blend",
            predecessorRefs: ["edge_plate_front"],
          },
        ],
      },
    },
    {
      id: "feat_bevel",
      type: "chamfer",
      targetBody: "body_plate",
      edges: ["edge_plate_front"],
      mode: "equal_distance",
      distance: 0.5,
      dependsOn: ["feat_round"],
      topology: {
        faces: [
          {
            id: "face_bevel",
            role: "chamfer",
            predecessorRefs: ["edge_plate_front"],
          },
        ],
      },
    },
  );
  assert.equal(validateJcad(modified).valid, true);

  const asymmetric = structuredClone(modified);
  Object.assign(asymmetric.features.at(-1), {
    mode: "two_distance",
    secondDistance: 0.25,
    referenceFace: "face_plate_start",
    flip: true,
  });
  assert.equal(validateJcad(asymmetric).valid, true);
  const distanceAngle = structuredClone(asymmetric);
  distanceAngle.features.at(-1).mode = "distance_angle";
  distanceAngle.features.at(-1).angle = 45;
  delete distanceAngle.features.at(-1).secondDistance;
  assert.equal(validateJcad(distanceAngle).valid, true);
  distanceAngle.features.at(-1).referenceFace = "face_missing";
  assert.equal(validateJcad(distanceAngle).issues.some((issue) => issue.code === "missing_face"), true);

  const missingLineage = structuredClone(modified);
  missingLineage.features[1].topology.faces[0].predecessorRefs = [];
  assert.equal(validateJcad(missingLineage).valid, false);

  const tangent = structuredClone(modified);
  tangent.features[0].topology.edges.push({
    id: "edge_plate_back",
    curveKind: "line",
    adjacentFaces: ["face_plate_start", "face_plate_bottom"],
    tangentPeers: ["edge_plate_front"],
  });
  tangent.features[0].topology.edges[0].tangentPeers = ["edge_plate_back"];
  assert.equal(validateJcad(tangent).valid, true);
  tangent.features[0].topology.edges[0].tangentPeers = ["edge_plate_front"];
  assert.equal(validateJcad(tangent).issues.some((issue) => issue.code === "self_tangent_peer"), true);
});

test("region-set profiles preserve exact curve provenance and multi-body results", async () => {
  const document = await example("01-rectangle-extrude.jcad");
  const feature = document.features[0];
  feature.profile = {
    kind: "region_set",
    selection: "explicit",
    regions: [
      {
        regionKey: "region:rectangle",
        outer: {
          uses: feature.profile.edges.map((entity) => ({ entity, orientation: "forward" })),
        },
        holes: [],
      },
    ],
  };
  delete feature.resultBody;
  feature.resultBodies = ["body_plate_a", "body_plate_b"];
  feature.topology.faces = feature.topology.faces.map((face, index) => ({
    ...face,
    sourceRegion: "region:rectangle",
    wireRole: "outer",
    resultBody: index % 2 === 0 ? "body_plate_a" : "body_plate_b",
  }));

  assert.equal(validateJcad(document).valid, true);
  assert.deepEqual(decodeJcad(encodeJcad(document)).features[0].resultBodies, ["body_plate_a", "body_plate_b"]);

  const allRegions = structuredClone(document);
  allRegions.features[0].profile = { kind: "region_set", selection: "all_bounded_regions" };
  assert.equal(validateJcad(allRegions).valid, true);

  allRegions.features[0].profile.regions = document.features[0].profile.regions;
  assert.equal(validateJcadSchema(allRegions).valid, false);

  const invalidDomain = structuredClone(document);
  invalidDomain.features[0].profile.regions[0].outer.uses[0].domain = { start: 0.5, end: 0.5 };
  assert.equal(validateJcad(invalidDomain).issues.some((issue) => issue.code === "invalid_curve_domain"), true);
});

test("repairable topology validation preserves source for core diagnostics", async () => {
  const document = await example("03-face-sketch-cut.jcad");
  document.sketches[1].plane.face = "face_removed_by_upstream_edit";

  assert.equal(validateJcad(document).issues.some((issue) => issue.code === "missing_face"), true);
  assert.equal(validateJcad(document, { repairableTopology: true }).valid, true);
  assert.equal(parseJcadJson(JSON.stringify(document), { repairableTopology: true }).sketches[1].plane.face, "face_removed_by_upstream_edit");
});

test("exact result topology is a durable downstream feature reference", async () => {
  const document = await example("01-rectangle-extrude.jcad");
  const owner = document.features[0];
  const body = owner.resultBody;
  const faces = [`${owner.id}:result-face:1`, `${owner.id}:result-face:2`];
  const edge = `${owner.id}:result-edge:1`;
  owner.topology.faces ??= [];
  owner.topology.edges ??= [];
  owner.topology.faces.push(...faces.map((id) => ({ id, role: "result", resultBody: body })));
  owner.topology.edges.push({
    id: edge,
    role: "result",
    resultBody: body,
    curveKind: "line",
    adjacentFaces: faces,
  });
  document.parameters.result_edge_radius = { name: "Result Edge Radius", value: 0.25, unit: "mm" };
  document.features.push({
    id: "feat_result_edge_fillet",
    type: "fillet",
    targetBody: body,
    edges: [edge],
    radius: { param: "result_edge_radius" },
    resultBody: body,
    dependsOn: [owner.id],
    topology: {
      faces: [{ id: "face_result_edge_blend", role: "blend", predecessorRefs: [edge] }],
      edges: [],
    },
  });

  assert.equal(validateJcad(document).valid, true, JSON.stringify(validateJcad(document).issues));
  const reopened = decodeJcad(encodeJcad(document));
  assert.equal(reopened.features[0].topology.edges.at(-1).role, "result");
  assert.deepEqual(reopened.features.at(-1).edges, [edge]);
});

test("face-boundary provenance preserves exact outer and hole wires", async () => {
  const document = await example("01-rectangle-extrude.jcad");
  const owner = document.features[0];
  const body = owner.resultBody;
  const face = `${owner.id}:result-face:annulus`;
  const outer = `${owner.id}:result-edge:outer`;
  const hole = `${owner.id}:result-edge:hole`;
  owner.topology.faces ??= [];
  owner.topology.edges ??= [];
  owner.topology.faces.push({ id: face, role: "result", resultBody: body });
  owner.topology.edges.push(
    { id: outer, role: "result", resultBody: body, curveKind: "circle", adjacentFaces: [face] },
    { id: hole, role: "result", resultBody: body, curveKind: "circle", adjacentFaces: [face] },
  );
  document.parameters.annular_fillet_radius = { name: "Annular Fillet Radius", value: 0.25, unit: "mm" };
  document.features.push({
    id: "feat_annular_boundary_fillet",
    type: "fillet",
    targetBody: body,
    edges: [outer, hole],
    radius: { param: "annular_fillet_radius" },
    resultBody: body,
    dependsOn: [owner.id],
    selectionProvenance: {
      mode: "face_boundary",
      seedEdge: outer,
      adjacentFace: face,
      boundaryWires: [
        { role: "outer", edges: [outer] },
        { role: "hole", edges: [hole] },
      ],
    },
    topology: {
      faces: [
        { id: "face_annular_outer_blend", role: "blend", sourceRegion: `${face}:outer:0`, wireRole: "outer", predecessorRefs: [outer] },
        { id: "face_annular_hole_blend", role: "blend", sourceRegion: `${face}:hole:0`, wireRole: "hole", predecessorRefs: [hole] },
      ],
      edges: [],
    },
  });

  assert.equal(validateJcad(document).valid, true, JSON.stringify(validateJcad(document).issues));
  const reopened = decodeJcad(encodeJcad(document));
  assert.deepEqual(reopened.features.at(-1).selectionProvenance.boundaryWires, [
    { role: "outer", edges: [outer] },
    { role: "hole", edges: [hole] },
  ]);

  reopened.features.at(-1).selectionProvenance.boundaryWires[1].edges = [outer];
  const invalid = validateJcad(reopened);
  assert.equal(invalid.issues.some((issue) => issue.code === "duplicate_boundary_edge"), true);
  assert.equal(invalid.issues.some((issue) => issue.code === "boundary_edge_unclassified"), true);
});

test("generated semantic face provenance supports exact face-plane sketches without admitting renderer ids", async () => {
  const document = await example("03-face-sketch-cut.jcad");
  document.sketches[1].plane.face = "face_exact_generated_1";
  document.sketches[1].plane.provenance = {
    kind: "generated",
    predecessorRefs: ["face_plate_end"],
  };

  assert.equal(validateJcadSchema(document).valid, true);
  assert.equal(validateJcad(document).valid, true);
  assert.deepEqual(decodeJcad(encodeJcad(document)).sketches[1].plane.provenance, {
    kind: "generated",
    predecessorRefs: ["face_plate_end"],
  });

  document.sketches[1].plane.face = "body_plate:face:5";
  assert.equal(validateJcad(document).issues.some((issue) => issue.code === "unstable_face_reference"), true);
});

async function example(name) {
  return JSON.parse(await readFile(path.join(examplesRoot, name), "utf8"));
}
