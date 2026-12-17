// codechi:test rit
mod integration {
    use super::super::{create_dirs::create_dirs, install_manifest::InstallManifest, item_kind::ItemKind};
    use shared::test_support::TempDir;

    #[test]
    fn zit_records_only_the_directories_it_created_outermost_first() {
        let t = TempDir::new("create-dirs");
        std::fs::create_dir(t.join("a")).unwrap();
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        create_dirs(&t.join("a/b/c"), &mut manifest).unwrap();
        assert!(t.join("a/b/c").is_dir());
        let dirs: Vec<_> = manifest.items.iter().map(|item| (item.kind, item.path.clone())).collect();
        assert_eq!(dirs, [(ItemKind::Dir, t.join("a/b")), (ItemKind::Dir, t.join("a/b/c"))]);
        create_dirs(&t.join("a/b/c"), &mut manifest).unwrap();
        assert_eq!(manifest.items.len(), 2);
    }
}
