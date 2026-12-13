//! `edge_marks_json`: an edge's marks as its JSON carries them (SPEC rule 49).

use crate::{confidence_json, EdgeMarks};
use serde_json::{Map, Value};

/// `{"confidence": <n>, "nameOnly": <bool>}` in that key order for an edge with either mark; `None` for an edge
/// with neither, whose JSON stays as the fork writes it.
pub fn edge_marks_json(marks: &EdgeMarks) -> Option<Map<String, Value>> {
    if !marks.name_only && !marks.low_confidence {
        return None;
    }
    let mut fields = Map::new();
    fields.insert("confidence".into(), confidence_json(marks.confidence));
    fields.insert("nameOnly".into(), Value::Bool(marks.name_only));
    Some(fields)
}
