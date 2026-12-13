//! `framework_changes_since`: the frameworks detected or lost since the last full index, from the two framework keys.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::framework_changes::FrameworkChanges;

/// The fork's `getFrameworkChangesSinceIndex` (`4fdda779`, `src/index.ts`:1097-1117). `since` is the
/// `frameworks_since_index` value: the string entries of its `added` and `removed` arrays count; a value that is
/// absent, empty or not JSON adds nothing. `at_index` is the `resolver_frameworks_at_index` value, read as the
/// fork's `parseNameList` (:168-176); only when it is a list of names is `detected_now` called, once, and its names
/// compared with it. `None` when neither gives a change.
pub(crate) fn framework_changes_since(
    since: Option<&str>,
    at_index: Option<&str>,
    detected_now: impl FnOnce() -> Vec<String>,
) -> Option<FrameworkChanges> {
    let mut added = BTreeSet::new();
    let mut removed = BTreeSet::new();
    if let Some(recorded) = since.and_then(|value| serde_json::from_str::<Value>(value).ok()) {
        added.extend(string_entries(recorded.get("added")));
        removed.extend(string_entries(recorded.get("removed")));
    }
    // The fork's `parseNameList` (:168-176): a JSON array of strings, else nothing. Empty text is not JSON, so it
    // reads as nothing, as the fork's `!value` check makes it.
    if let Some(at_index) = at_index.and_then(|value| serde_json::from_str::<Vec<String>>(value).ok()) {
        let now = detected_now();
        added.extend(now.iter().filter(|name| !at_index.contains(name)).cloned());
        removed.extend(at_index.iter().filter(|name| !now.contains(name)).cloned());
    }
    if added.is_empty() && removed.is_empty() {
        return None;
    }
    // A `BTreeSet` iterates in byte order. Framework names are ASCII, so that is the order the fork's default
    // `sort()` gives.
    Some(FrameworkChanges { added: added.into_iter().collect(), removed: removed.into_iter().collect() })
}

/// The string entries of `list` when it is an array; nothing otherwise (the fork's `names`, :1098).
fn string_entries(list: Option<&Value>) -> Vec<String> {
    list.and_then(Value::as_array)
        .map(|entries| entries.iter().filter_map(Value::as_str).map(str::to_string).collect())
        .unwrap_or_default()
}
