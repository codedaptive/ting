use crate::paths::{record_path, registry_dir};
use ccsrv_lock::lockfile::write_exclusive_temp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use shared_paths::canonical_path;
use std::io;
use std::path::Path;

/// A registered root. `common_dir` is written as `null` when absent; `seed_nonce` is left out when absent, as the
/// fork's optional `seedNonce`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegisteredProject {
    /// The canonical root (`shared::git::canonical_path`).
    pub root: String,
    /// Realpath of the repository's git common dir, recorded at registration; None outside git or when not recorded.
    pub common_dir: Option<String>,
    /// Bitmap of `PROJECT_FLAG_*`.
    pub flags: u32,
    /// ISO 8601 time of first registration; re-registering keeps it.
    pub registered_at: String,
    /// The nonce the last seed or cold build at this root wrote into its database. None when Ting never made
    /// an index here; teardown then never deletes the index, it only unregisters the root.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed_nonce: Option<String>,
}

/// The record of `root` (by its canonical path), or None when there is none, it does not parse, or it names another
/// root. Takes no lock: records are replaced by rename, so each read sees a whole one.
pub fn registered_project_of(state_dir: &Path, root: &Path) -> Option<RegisteredProject> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    let text = std::fs::read_to_string(record_path(state_dir, &canonical)).ok()?;
    parse_record(&text, &canonical)
}

/// The record in `text` when it is one for `canonical_root`; None when it does not parse, a field is missing or of
/// the wrong type, or it names another root. As the fork's `isRecord`: `commonDir` must be present (null or a
/// string), and `seedNonce` absent or a string, so a present null is rejected rather than read as absent.
pub fn parse_record(text: &str, canonical_root: &str) -> Option<RegisteredProject> {
    let value: Value = serde_json::from_str(text).ok()?;
    let fields = value.as_object()?;
    if !fields.contains_key("commonDir") || fields.get("seedNonce").is_some_and(Value::is_null) {
        return None;
    }
    let rec: RegisteredProject = serde_json::from_value(value).ok()?;
    (rec.root == canonical_root).then_some(rec)
}

/// Every valid record in the registry, sorted by root. A registry that cannot be read lists nothing. Each `.json`
/// file is read and checked by `parse_record` against the root it names, so a file that cannot be read or fails
/// those checks is skipped. Taken without the record lock: a record is only ever replaced whole, by a rename.
pub fn list_registered_projects(state_dir: &Path) -> Vec<RegisteredProject> {
    let Ok(entries) = std::fs::read_dir(registry_dir(state_dir)) else {
        return Vec::new();
    };
    valid_records_by_root(
        entries
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".json"))
            .filter_map(|entry| std::fs::read_to_string(entry.path()).ok()),
    )
}

/// The records among `texts` that `parse_record` accepts against the string `root` each names, sorted by root; a
/// text that is not JSON, names no string root, or fails `parse_record` is dropped.
pub(crate) fn valid_records_by_root(texts: impl IntoIterator<Item = String>) -> Vec<RegisteredProject> {
    let mut records: Vec<RegisteredProject> = texts
        .into_iter()
        .filter_map(|text| {
            let value: Value = serde_json::from_str(&text).ok()?;
            parse_record(&text, value.get("root")?.as_str()?)
        })
        .collect();
    records.sort_by(|a, b| a.root.cmp(&b.root));
    records
}

/// Writes a record, `rec`, to `file` atomically, so a reader never sees it half-written: pretty-printed JSON (two
/// spaces) and a trailing newline, as the fork, into a fresh 0600 temp file beside it (named by
/// `write_exclusive_temp`, not as the fork names it), renamed over the file. The temp file is removed when the rename
/// fails.
pub(crate) fn write_record<T: Serialize>(file: &Path, rec: &T) -> io::Result<()> {
    let text = serde_json::to_string_pretty(rec)? + "\n";
    let tmp = write_exclusive_temp(file, &text)?;
    std::fs::rename(&tmp, file).inspect_err(|_| {
        let _ = std::fs::remove_file(&tmp);
    })
}
