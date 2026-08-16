import type { JcadEntity } from "./types.js";

export const SKETCH_DATUM_NAMESPACE = "datum:sketch:" as const;
export const SKETCH_ORIGIN_ID = `${SKETCH_DATUM_NAMESPACE}origin` as const;
export const SKETCH_X_AXIS_ID = `${SKETCH_DATUM_NAMESPACE}x-axis` as const;
export const SKETCH_Y_AXIS_ID = `${SKETCH_DATUM_NAMESPACE}y-axis` as const;

export type JcadSketchDatumId =
  | typeof SKETCH_ORIGIN_ID
  | typeof SKETCH_X_AXIS_ID
  | typeof SKETCH_Y_AXIS_ID;

export function sketchDatumEntityType(id: string): JcadEntity["type"] | undefined {
  if (id === SKETCH_ORIGIN_ID) return "point";
  if (id === SKETCH_X_AXIS_ID || id === SKETCH_Y_AXIS_ID) return "line";
  return undefined;
}

export function isReservedSketchDatumId(id: string): boolean {
  return id.startsWith(SKETCH_DATUM_NAMESPACE);
}
