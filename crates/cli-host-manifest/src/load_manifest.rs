//! `load_manifest`: read the install manifest.

use cli_host_harness::Harness;
use super::install_manifest::InstallManifest;
use super::item_kind::ItemKind;
use super::manifest_item::ManifestItem;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// The manifest at `path`, None when there is no file. A file that is not a manifest is an error, so neither
/// install nor uninstall acts on a record it cannot read.
pub fn load_manifest(path: &Path) -> Result<Option<InstallManifest>, String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    let bad = || format!("{} is not an install manifest", path.display());
    let json: Value = serde_json::from_str(&text).map_err(|_| bad())?;
    let items = json.get("items").and_then(Value::as_array).ok_or_else(bad)?;
    let items = items.iter().map(read_item).collect::<Option<Vec<_>>>().ok_or_else(bad)?;
    Ok(Some(InstallManifest { path: path.to_path_buf(), items }))
}

fn read_item(item: &Value) -> Option<ManifestItem> {
    let text = |key: &str| item.get(key).and_then(Value::as_str);
    let kind = ItemKind::ALL.into_iter().find(|kind| Some(kind.name()) == text("kind"))?;
    let harness = match text("harness") {
        Some("cursor") => Some(Harness::Cursor),
        Some(id) => Some(Harness::from_id(id)?),
        None => None,
    };
    let path = if kind == ItemKind::Mcp && harness == Some(Harness::Grok) {
        if text("name")? != cli_host_json::NAME || text("scope")? != "user" || item.get("path").is_some() {
            return None;
        }
        PathBuf::new()
    } else {
        PathBuf::from(text("path").filter(|path| !path.is_empty())?)
    };
    Some(ManifestItem {
        kind,
        path,
        target: text("target").map(PathBuf::from),
        harness,
        command: text("command").map(str::to_owned),
        url: text("url").map(str::to_owned),
        created_file: item.get("created_file").and_then(Value::as_bool).unwrap_or(false),
        created_servers: item.get("created_servers").and_then(Value::as_bool).unwrap_or(false),
        digest: text("digest").map(str::to_owned),
    })
}
