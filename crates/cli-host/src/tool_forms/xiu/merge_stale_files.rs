use serde_json::{json, Value};

pub(crate) fn merge_stale_files(stale: &[String], answer: &Value) -> Value {
    let named = answer["staleFiles"].as_array().into_iter().flatten().filter_map(Value::as_str);
    let mut paths: Vec<&str> = Vec::new();
    for path in stale.iter().map(String::as_str).chain(named) {
        if !paths.contains(&path) {
            paths.push(path);
        }
    }
    let mut merged = answer.clone();
    if answer.is_object() && !paths.is_empty() {
        merged["staleFiles"] = json!(paths);
    }
    merged
}
