//! `retire_unplaced_items`: remove what an earlier install recorded and this install does not place.

use super::{
    install_manifest::InstallManifest, item_kind::ItemKind, manifest_item::ManifestItem, remove_item::remove_item,
    save_manifest::save_manifest,
};
use std::io::Write;
use std::path::Path;

/// Removes, by uninstall's rules (`remove_item`), every recorded link, since install places none, and, when this
/// install placed the binary at `placed`, every recorded binary at another path that no recorded MCP entry or login
/// service runs. With `placed` None the recorded binaries stay: the binary the harnesses run may be one of them. A
/// recorded login service is never retired here. An item now gone
/// is dropped from the manifest, which is saved when any was; one left on disk (changed since install) keeps its
/// record, as does one whose removal failed, whose message is in the returned error (the other items still run).
pub(super) fn retire_unplaced_items(
    manifest: &mut InstallManifest,
    placed: Option<&Path>,
    out: &mut dyn Write,
) -> Result<(), String> {
    let mut errors = Vec::new();
    let mut gone = Vec::new();
    for item in manifest.items.iter().filter(|item| is_unplaced(item, placed, &manifest.items)) {
        match remove_item(item, out) {
            Ok(true) => gone.push(item.clone()),
            Ok(false) => {}
            Err(message) => errors.push(message),
        }
    }
    if !gone.is_empty() {
        manifest.items.retain(|item| !gone.contains(item));
        errors.extend(save_manifest(manifest).err());
    }
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors.join("; "))
    }
}

/// A binary an MCP entry or the login service runs is held: each records its command as the path's display string.
fn is_unplaced(item: &ManifestItem, placed: Option<&Path>, items: &[ManifestItem]) -> bool {
    match item.kind {
        ItemKind::Link => true,
        ItemKind::Binary => {
            let command = item.path.display().to_string();
            let held = items.iter().any(|other| matches!(other.kind, ItemKind::Mcp | ItemKind::Service) && other.command.as_deref() == Some(command.as_str()));
            placed.is_some_and(|placed| item.path != placed) && !held
        }
        ItemKind::Skill | ItemKind::Mcp | ItemKind::Dir | ItemKind::Service => false,
    }
}
