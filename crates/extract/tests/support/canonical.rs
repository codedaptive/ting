use std::path::PathBuf;
use serde_json::{json, Value};
use shared::ExtractionResult;

/// Keys sorted at every level (the fork's `JSON.stringify(x, Object.keys(x).sort())`).
fn sorted(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = map.into_iter().collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            let mut out = serde_json::Map::new();
            for (k, v) in entries {
                out.insert(k, sorted(v));
            }
            Value::Object(out)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sorted).collect()),
        other => other,
    }
}

/// Each item canonical, the list sorted by its JSON text: order-free, as the fork's parity tests compare.
fn canon_list<T: serde::Serialize>(items: &[T], drop: Option<&str>) -> Value {
    let mut values: Vec<Value> = items
        .iter()
        .map(|item| {
            let mut v = serde_json::to_value(item).expect("serialize");
            if let (Some(key), Value::Object(map)) = (drop, &mut v) {
                map.remove(key);
            }
            sorted(v)
        })
        .collect();
    values.sort_by_key(|v| v.to_string());
    Value::Array(values)
}

/// The result as its golden holds it: nodes without `updatedAt` (a timestamp), edges, references, errors.
pub fn canon(result: &ExtractionResult) -> Value {
    json!({
        "nodes": canon_list(&result.nodes, Some("updatedAt")),
        "edges": canon_list(&result.edges, None),
        "unresolvedReferences": canon_list(&result.unresolved_references, None),
        "errors": canon_list(&result.errors, None),
    })
}

/// The golden file for a fixture.
pub fn golden_path(fixture: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../extract/tests/extract/golden").join(format!("{fixture}.json"))
}
