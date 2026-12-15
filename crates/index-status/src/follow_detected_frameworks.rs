//! `follow_detected_frameworks`: the frameworks a sync detected against the last full index's.

/// The value a sync writes under `FRAMEWORKS_SINCE_INDEX_KEY`, or `None` for no write (the fork's
/// `followDetectedFrameworks`, `4fdda779`, `src/index.ts`:1065-1078). `at_index` is the stored
/// `FRAMEWORKS_AT_INDEX_KEY`, read like the fork's `parseNameList` (:168-176): absent, empty or not a JSON list of
/// strings means the index predates the record, so nothing is compared or written (:1070-1071). Otherwise the names
/// in `detected` (sorted) the index lacks are `added`, and the index's names (in its order) `detected` lacks are
/// `removed` (:1066, 1072-1073); the value is `{"added":[...],"removed":[...]}` when either is non-empty, else ""
/// (:1074). It is returned only when it differs from `since`, the stored value, absent read as "" (:1075).
pub(super) fn follow_detected_frameworks(
    detected: &[String],
    at_index: Option<&str>,
    since: Option<&str>,
) -> Option<String> {
    let at_index: Vec<String> = serde_json::from_str(at_index?).ok()?;
    let mut now = detected.to_vec();
    now.sort();
    let added: Vec<&String> = now.iter().filter(|name| !at_index.contains(name)).collect();
    let removed: Vec<&String> = at_index.iter().filter(|name| !now.contains(name)).collect();
    let value = if added.is_empty() && removed.is_empty() {
        String::new()
    } else {
        serde_json::json!({ "added": added, "removed": removed }).to_string()
    };
    (since.unwrap_or("") != value).then_some(value)
}
