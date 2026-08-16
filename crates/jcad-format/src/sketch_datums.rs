use crate::EntityKind;

pub const SKETCH_DATUM_NAMESPACE: &str = "datum:sketch:";
pub const SKETCH_ORIGIN_ID: &str = "datum:sketch:origin";
pub const SKETCH_X_AXIS_ID: &str = "datum:sketch:x-axis";
pub const SKETCH_Y_AXIS_ID: &str = "datum:sketch:y-axis";

pub fn sketch_datum_entity_kind(id: &str) -> Option<EntityKind> {
    match id {
        SKETCH_ORIGIN_ID => Some(EntityKind::Point),
        SKETCH_X_AXIS_ID | SKETCH_Y_AXIS_ID => Some(EntityKind::Line),
        _ => None,
    }
}

pub fn is_reserved_sketch_datum_id(id: &str) -> bool {
    id.starts_with(SKETCH_DATUM_NAMESPACE)
}
