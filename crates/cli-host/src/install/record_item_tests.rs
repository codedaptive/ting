// codechi:test rit
mod integration {
    use super::super::{install_manifest::InstallManifest, item_kind::ItemKind, load_manifest::load_manifest, manifest_item::ManifestItem, record_item::record_item};
    use shared::test_support::TempDir;
    use std::path::Path;

    #[test]
    fn zit_replacement_keeps_created_servers() {
        let t = TempDir::new("record-servers");
        let mut manifest = InstallManifest { path: t.join("install.json"), items: Vec::new() };
        let path = Path::new("/h/.claude.json");
        record_item(&mut manifest, ManifestItem { created_servers: true, ..ManifestItem::new(ItemKind::Mcp, path) }).unwrap();
        record_item(&mut manifest, ManifestItem::new(ItemKind::Mcp, path)).unwrap();
        assert!(manifest.items[0].created_servers);
        assert!(load_manifest(&manifest.path).unwrap().unwrap().items[0].created_servers);
    }

    #[test]
    fn zit_merges_by_kind_and_path_keeping_created_file_and_saves() {
        let t = TempDir::new("record-item");
        let mut manifest = InstallManifest { path: t.join("install.json"), items: Vec::new() };
        let config = Path::new("/h/.claude.json");
        record_item(&mut manifest, ManifestItem { created_file: true, ..ManifestItem::new(ItemKind::Mcp, config) }).unwrap();
        record_item(&mut manifest, ManifestItem::new(ItemKind::Skill, Path::new("/h/SKILL.md"))).unwrap();
        record_item(&mut manifest, ManifestItem { command: Some("/new".into()), ..ManifestItem::new(ItemKind::Mcp, config) }).unwrap();
        record_item(&mut manifest, ManifestItem::new(ItemKind::Dir, config)).unwrap();
        let kinds: Vec<ItemKind> = manifest.items.iter().map(|item| item.kind).collect();
        assert_eq!(kinds, [ItemKind::Mcp, ItemKind::Skill, ItemKind::Dir]);
        assert_eq!((manifest.items[0].command.as_deref(), manifest.items[0].created_file), (Some("/new"), true));
        assert_eq!(load_manifest(&t.join("install.json")).unwrap().unwrap().items, manifest.items);
    }
}
