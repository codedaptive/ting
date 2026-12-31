use serde_json::Value;
use std::collections::HashSet;

pub fn marked_stale(answer: &Value) -> Vec<String> {
    let mut seen = HashSet::new();
    std::iter::once(answer)
        .chain(answer["files"].as_array().into_iter().flatten())
        .filter(|entry| entry["stale"] == true)
        .filter_map(|entry| entry["file"].as_str())
        .filter(|path| seen.insert(*path))
        .map(str::to_owned)
        .collect()
}
