//! The entries of a JSON answer, with the marks each carried.
use serde_json::{Map, Value};

use crate::json_core_entries::json_core_entries;
use crate::scorecard::ReturnedEntry;

/// One entry for every object, at any depth, that json_core_entries reads as an entry, in document order, with
/// `confidence` from the object's number field `confidence` and `name_only` from its bool field `nameOnly`
/// (server spec rule 49; None and false when absent). Each object is read on its own: json_core_entries sees a
/// copy holding only the object's non-object, non-array fields, so a child's entry is never counted twice.
pub fn json_returned_entries(json: &Value) -> Vec<ReturnedEntry> {
    let mut out = Vec::new();
    collect(json, &mut out);
    out
}

fn collect(value: &Value, out: &mut Vec<ReturnedEntry>) {
    match value {
        Value::Object(map) => {
            out.extend(entry(map));
            map.values().for_each(|child| collect(child, out));
        }
        Value::Array(items) => items.iter().for_each(|item| collect(item, out)),
        _ => {}
    }
}

fn entry(map: &Map<String, Value>) -> Option<ReturnedEntry> {
    let fields: Map<String, Value> = map
        .iter()
        .filter(|(_, v)| !v.is_object() && !v.is_array())
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    let core = json_core_entries(&Value::Object(fields)).pop_first()?;
    Some(ReturnedEntry {
        symbol: core.symbol,
        file: core.file,
        line: core.line,
        confidence: map.get("confidence").and_then(Value::as_f64),
        name_only: map.get("nameOnly").and_then(Value::as_bool).unwrap_or(false),
    })
}
