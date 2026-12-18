use super::{item_kind::ItemKind, manifest_item::ManifestItem};
use std::path::Path;

impl ManifestItem {
    pub(super) fn new(kind: ItemKind, path: &Path) -> ManifestItem {
        ManifestItem {
            kind,
            path: path.to_path_buf(),
            target: None,
            harness: None,
            scope: None,
            command: None,
            url: None,
            created_file: false,
            created_servers: false,
            digest: None,
        }
    }
}
