//! `InstallManifest`: the record of what install placed, which uninstall removes.

use super::manifest_item::ManifestItem;
use std::path::PathBuf;

/// The items install placed, and the file they are saved in
/// (`install.json` in `default_state_dir`).
pub struct InstallManifest {
    pub path: PathBuf,
    pub items: Vec<ManifestItem>,
}
