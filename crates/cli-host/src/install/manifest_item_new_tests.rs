// codechi:test zit
use super::{item_kind::ItemKind, manifest_item::ManifestItem};
use std::path::{Path, PathBuf};

#[test]
fn zut_new_item_has_only_kind_and_path() {
    let item = ManifestItem::new(ItemKind::Skill, Path::new("/h/SKILL.md"));
    assert_eq!(item.kind, ItemKind::Skill);
    assert_eq!(item.path, PathBuf::from("/h/SKILL.md"));
    assert!(item.target.is_none() && item.harness.is_none() && item.command.is_none() && !item.created_file);
    assert_eq!(item.digest, None);
    assert_eq!(item.scope, None);
    assert_eq!(item.url, None);
    assert!(!item.created_servers);
}
