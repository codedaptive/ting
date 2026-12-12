use super::{
    install_manifest::InstallManifest, item_kind::ItemKind, manifest_item::ManifestItem, remove_item::remove_item,
    install_system::InstallSystem, save_manifest::save_manifest,
};
use std::io::Write;
use std::path::Path;

pub(super) fn retire_unplaced_items(
    manifest: &mut InstallManifest,
    placed: Option<&Path>,
    system: &dyn InstallSystem,
    path_var: Option<&str>,
    out: &mut dyn Write,
) -> Result<(), String> {
    let mut errors = Vec::new();
    let mut gone = Vec::new();
    for item in manifest.items.iter().filter(|item| is_unplaced(item, placed, &manifest.items)) {
        match remove_item(item, system, path_var, out) {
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
