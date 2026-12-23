use std::collections::BTreeSet;

use serde_json::Value;

use super::FrameworkChanges;

pub(crate) fn framework_changes_since(
    since: Option<&str>,
    at_index: Option<&str>,
    now: Option<&str>,
) -> Option<FrameworkChanges> {
    let mut added = BTreeSet::new();
    let mut removed = BTreeSet::new();
    if let Some(recorded) = since.and_then(|value| serde_json::from_str::<Value>(value).ok()) {
        added.extend(string_entries(recorded.get("added")));
        removed.extend(string_entries(recorded.get("removed")));
    }
    let names = |value| serde_json::from_str::<BTreeSet<String>>(value).ok();
    if let (Some(before), Some(current)) = (at_index.and_then(names), now.and_then(names)) {
        added.extend(current.difference(&before).cloned());
        removed.extend(before.difference(&current).cloned());
    }
    if added.is_empty() && removed.is_empty() {
        return None;
    }
    Some(FrameworkChanges { added: added.into_iter().collect(), removed: removed.into_iter().collect() })
}

fn string_entries(list: Option<&Value>) -> Vec<String> {
    list.and_then(Value::as_array)
        .map(|entries| entries.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}
