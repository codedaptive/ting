//! `workspace_fingerprint`: a stable digest of the workspace map.

use serde_json::json;
use sha2::{Digest, Sha256};

use super::package_entries::WorkspacePackages;

/// The workspace map as a stable string: every name, scope, directory and declared entry an import can be resolved by.
/// Two loads that agree on it resolve every package import the same way. `none` for no workspace; otherwise the
/// sha256 hex of its canonical JSON.
pub fn workspace_fingerprint(ws: Option<&WorkspacePackages>) -> String {
    let Some(ws) = ws else { return "none".into() };
    let scoped: Vec<_> = ws
        .scoped_by_name
        .iter()
        .map(|(dir, names)| json!([dir, names]))
        .collect();
    let entries: Vec<_> = ws
        .entries_by_dir
        .iter()
        .map(|(dir, e)| {
            json!([
                dir,
                e.exports.as_deref().unwrap_or_default(),
                e.main.as_deref().unwrap_or_default()
            ])
        })
        .collect();
    let canonical = json!({
        "byName": ws.by_name, "entryByName": ws.entry_by_name, "scoped": scoped, "entries": entries,
    });
    Sha256::digest(canonical.to_string().as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
