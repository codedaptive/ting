//! `save_manifest`: write the install manifest.

use super::install_manifest::InstallManifest;
use super::manifest_item::ManifestItem;
use serde_json::{json, Map, Value};

/// Writes `{"items": [...]}` to the manifest's path, creating the state directory when missing. The state directory
/// is not recorded as placed: the server keeps its own files there, and uninstall never removes it. Install can be
/// the first to create that folder, and the server leaves an existing folder's ACL alone, so on Windows the missing
/// folders are created as the server creates them (`ensure_state_dir`: owner-only, inherited by what is written
/// under them); elsewhere with `create_dir_all`.
pub fn save_manifest(manifest: &InstallManifest) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("cannot write {}: {e}", manifest.path.display());
    if let Some(dir) = manifest.path.parent() {
        #[cfg(windows)]
        server_host_proxy::daemon::ensure_state_dir(dir).map_err(fail)?;
        #[cfg(not(windows))]
        std::fs::create_dir_all(dir).map_err(fail)?;
    }
    let items: Vec<Value> = manifest.items.iter().map(item_json).collect();
    let text = serde_json::to_string_pretty(&json!({ "items": items })).unwrap_or_default();
    std::fs::write(&manifest.path, text + "\n").map_err(fail)
}

fn item_json(item: &ManifestItem) -> Value {
    let mut object = Map::new();
    object.insert("kind".into(), item.kind.name().into());
    if item.is_grok_mcp() {
        object.insert("name".into(), cli_host_json::NAME.into());
        object.insert("scope".into(), "user".into());
    } else {
        object.insert("path".into(), item.path.display().to_string().into());
    }
    if let Some(target) = &item.target {
        object.insert("target".into(), target.display().to_string().into());
    }
    if let Some(harness) = item.harness {
        object.insert("harness".into(), harness.id().into());
    }
    if let Some(command) = &item.command {
        object.insert("command".into(), command.clone().into());
    }
    if let Some(url) = &item.url {
        object.insert("url".into(), url.clone().into());
    }
    if item.created_file {
        object.insert("created_file".into(), true.into());
    }
    if item.created_servers {
        object.insert("created_servers".into(), true.into());
    }
    if let Some(digest) = &item.digest {
        object.insert("digest".into(), digest.clone().into());
    }
    Value::Object(object)
}
