import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

import {
  JCAD_FORMAT,
  JCAD_VERSION,
  JcadError,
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
  assert.equal(names.length, 5);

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

test("repairable topology validation preserves source for core diagnostics", async () => {
  const document = await example("03-face-sketch-cut.jcad");
  document.sketches[1].plane.face = "face_removed_by_upstream_edit";

  assert.equal(validateJcad(document).issues.some((issue) => issue.code === "missing_face"), true);
  assert.equal(validateJcad(document, { repairableTopology: true }).valid, true);
  assert.equal(parseJcadJson(JSON.stringify(document), { repairableTopology: true }).sketches[1].plane.face, "face_removed_by_upstream_edit");
});

async function example(name) {
  return JSON.parse(await readFile(path.join(examplesRoot, name), "utf8"));
}
