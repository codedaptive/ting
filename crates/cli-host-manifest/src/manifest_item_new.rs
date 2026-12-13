//! `ManifestItem::new`: an item with only its kind and path.

use super::item_kind::ItemKind;
use super::manifest_item::ManifestItem;
use std::path::Path;

impl ManifestItem {
    /// The item for `path` with no target, harness, command, url or digest and neither creation flag; callers set those
    /// with struct update syntax.
    pub fn new(kind: ItemKind, path: &Path) -> ManifestItem {
        ManifestItem {
            kind,
            path: path.to_path_buf(),
            target: None,
            harness: None,
            command: None,
            url: None,
            created_file: false,
            created_servers: false,
            digest: None,
        }
    }
}
