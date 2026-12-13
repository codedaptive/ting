//! `create_dirs`: create a directory and its missing parents, recording each one install created.

use super::install_manifest::InstallManifest;
use super::item_kind::ItemKind;
use super::manifest_item::ManifestItem;
use super::record_item::record_item;
use std::path::Path;

/// Creates the missing directories down to `dir`, outermost first, and records each so uninstall can remove it
/// again once it is empty. Directories that already existed are not recorded.
pub fn create_dirs(dir: &Path, manifest: &mut InstallManifest) -> Result<(), String> {
    let missing: Vec<&Path> = dir.ancestors().take_while(|path| !path.as_os_str().is_empty() && !path.exists()).collect();
    for path in missing.into_iter().rev() {
        std::fs::create_dir(path).map_err(|e| format!("cannot create {}: {e}", path.display()))?;
        record_item(manifest, ManifestItem::new(ItemKind::Dir, path))?;
    }
    Ok(())
}
