// codechi:test rit
mod integration {
    use super::super::fake_install_system::FakeInstallSystem;
    use super::super::{item_kind::ItemKind, manifest_item::ManifestItem, remove_item::remove_item};
    use shared::test_support::TempDir;
    #[cfg(unix)]
    use std::os::unix::fs::symlink;

    #[test]
    fn zit_unreadable_item_path_is_an_error_not_gone() {
        let t = TempDir::new("unreadable-item");
        std::fs::write(t.join("file"), b"x").unwrap();
        let mut out = Vec::new();
        let result = remove_item(&ManifestItem::new(ItemKind::Binary, &t.join("file").join("binary")), &FakeInstallSystem::new(), None, &mut out);
        assert!(result.is_err(), "a lookup error other than NotFound must not be treated as gone");
        assert_eq!(std::fs::read(t.join("file")).unwrap(), b"x");
        assert!(!String::from_utf8(out).unwrap().contains("it is gone"));
    }

    #[test]
    fn zit_file_removal_requires_matching_digest() {
        let t = TempDir::new("remove-digest");
        for (kind, name) in [(ItemKind::Binary, "binary"), (ItemKind::Skill, "skill"), (ItemKind::Service, "service")] {
            for (index, digest) in [None, Some("fnv1a64:af63dc4c8601ec8c"), Some("fnv1a64:af63f54c86021707")].into_iter().enumerate() {
                let path = t.join(&format!("{name}-{index}"));
                std::fs::write(&path, b"x").unwrap();
                let item = ManifestItem { digest: digest.map(str::to_owned), ..ManifestItem::new(kind, &path) };
                let mut out = Vec::new();
                assert_eq!(remove_item(&item, &FakeInstallSystem::new(), None, &mut out).unwrap(), index == 2);
                assert_eq!(path.exists(), index != 2);
                if index != 2 { assert!(String::from_utf8(out).unwrap().contains("changed since install")); }
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn zit_removes_only_what_is_still_as_placed() {
        let t = TempDir::new("remove-item");
        let mut out = Vec::new();
        std::fs::write(t.join("binary"), b"x").unwrap();
        assert!(remove_item(&ManifestItem { digest: Some("fnv1a64:af63f54c86021707".into()), ..ManifestItem::new(ItemKind::Binary, &t.join("binary")) }, &FakeInstallSystem::new(), None, &mut out).unwrap());
        assert!(!t.join("binary").exists());
        symlink(t.join("elsewhere"), t.join("link")).unwrap();
        let link = ManifestItem { target: Some(t.join("binary")), ..ManifestItem::new(ItemKind::Link, &t.join("link")) };
        assert!(!remove_item(&link, &FakeInstallSystem::new(), None, &mut out).unwrap());
        assert!(std::fs::symlink_metadata(t.join("link")).is_ok());
        std::fs::create_dir_all(t.join("dir/inner")).unwrap();
        assert!(!remove_item(&ManifestItem::new(ItemKind::Dir, &t.join("dir")), &FakeInstallSystem::new(), None, &mut out).unwrap());
        assert!(t.join("dir").is_dir());
        assert!(remove_item(&ManifestItem::new(ItemKind::Dir, &t.join("dir/inner")), &FakeInstallSystem::new(), None, &mut out).unwrap());
        assert!(!t.join("dir/inner").exists());
        std::fs::create_dir(t.join("skill")).unwrap();
        assert!(!remove_item(&ManifestItem::new(ItemKind::Skill, &t.join("skill")), &FakeInstallSystem::new(), None, &mut out).unwrap());
        assert!(t.join("skill").is_dir());
        let text = String::from_utf8(out).unwrap();
        assert_eq!(text.matches("changed since install").count(), 2);
        assert!(text.contains(&format!("left {}: not empty", t.join("dir").display())));
    }
}
