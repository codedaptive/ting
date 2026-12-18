use std::collections::HashMap;

use serde_json::Value;

pub fn node_files(value: &Value) -> HashMap<&str, &str> {
    let mut files = HashMap::new();
    collect_files(value, &mut files);
    files
}

fn collect_files<'a>(value: &'a Value, out: &mut HashMap<&'a str, &'a str>) {
    match value {
        Value::Object(map) => {
            if let (Some(id), Some(file)) = (
                map.get("id").and_then(Value::as_str),
                map.get("filePath").and_then(Value::as_str),
            ) {
                out.entry(id).or_insert(file);
            }
            map.values().for_each(|child| collect_files(child, out));
        }
        Value::Array(items) => items.iter().for_each(|item| collect_files(item, out)),
        _ => {}
    }
}
