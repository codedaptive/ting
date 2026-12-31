use std::collections::BTreeSet;

use serde_json::Value;

use super::FrameworkChanges;

pub(crate) fn framework_changes_since(
    since: Option<&str>,
    at_index: Option<&str>,
    detected_now: impl FnOnce() -> Option<Vec<String>>,
) -> Option<FrameworkChanges> {
    let mut added = BTreeSet::new();
    let mut removed = BTreeSet::new();
    if let Some(recorded) = since.and_then(|value| serde_json::from_str::<Value>(value).ok()) {
        added.extend(string_entries(recorded.get("added")));
        removed.extend(string_entries(recorded.get("removed")));
    }
    let at_index = at_index.and_then(|value| serde_json::from_str::<Vec<String>>(value).ok());
    if let Some((at_index, now)) = at_index.and_then(|names| Some((names, detected_now()?))) {
        added.extend(now.iter().filter(|name| !at_index.contains(name)).cloned());
        removed.extend(at_index.iter().filter(|name| !now.contains(name)).cloned());
    }
    if added.is_empty() && removed.is_empty() {
        return None;
    }
    Some(FrameworkChanges { added: added.into_iter().collect(), removed: removed.into_iter().collect() })
}

/// The string entries of `list` when it is an array; nothing otherwise (the fork's `names`, :1098).
fn string_entries(list: Option<&Value>) -> Vec<String> {
    list.and_then(Value::as_array)
        .map(|entries| entries.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}
