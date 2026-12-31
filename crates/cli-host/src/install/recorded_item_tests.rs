// codechi:test zit
use super::{install_manifest::InstallManifest, item_kind::ItemKind, manifest_item::ManifestItem, recorded_item::recorded_item};
use std::path::{Path, PathBuf};

#[test]
fn zut_finds_by_kind_and_path_together() {
    let manifest = InstallManifest {
        path: PathBuf::from("/s/install.json"),
        items: vec![ManifestItem::new(ItemKind::Link, Path::new("/b/ts")), ManifestItem::new(ItemKind::Binary, Path::new("/b/ccting"))],
    };
    assert_eq!(recorded_item(&manifest, ItemKind::Link, Path::new("/b/ts")).map(|item| item.kind), Some(ItemKind::Link));
    assert!(recorded_item(&manifest, ItemKind::Binary, Path::new("/b/ts")).is_none());
    assert!(recorded_item(&manifest, ItemKind::Link, Path::new("/b/ccting")).is_none());
}
