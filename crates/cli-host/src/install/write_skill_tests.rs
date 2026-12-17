// codechi:test rit
mod integration {
    use super::super::{harness::Harness, install_manifest::InstallManifest, item_kind::ItemKind, write_skill::write_skill};
    use shared::test_support::TempDir;

    #[cfg(unix)]
    #[test]
    fn zit_dangling_skill_link_is_left_untouched() {
        let t = TempDir::new("dangling-skill");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let path = t.join("SKILL.md");
        let target = t.join("missing");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let mut out = Vec::new();
        write_skill(&path, Harness::Claude, &mut manifest, &mut out).unwrap();
        assert!(!target.exists());
        assert_eq!(std::fs::read_link(&path).unwrap(), target);
        assert!(String::from_utf8(out).unwrap().contains("skipped the claude skill"));
    }

    #[test]
    fn zit_skill_digest_guards_replacement_and_is_recorded() {
        let t = TempDir::new("skill-digest");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let path = t.join("SKILL.md");
        let mut out = Vec::new();
        write_skill(&path, Harness::Claude, &mut manifest, &mut out).unwrap();
        let item = manifest.items.iter().find(|i| i.kind == ItemKind::Skill).unwrap();
        assert!(item.digest.is_some());
        write_skill(&path, Harness::Claude, &mut manifest, &mut out).unwrap();
        assert!(std::fs::read_to_string(&path).unwrap().starts_with("---\nname: ccting\n"));
        std::fs::write(&path, "user edit").unwrap();
        out.clear();
        write_skill(&path, Harness::Claude, &mut manifest, &mut out).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "user edit");
        assert!(String::from_utf8(out).unwrap().contains("skipped"));
    }

    #[cfg(unix)]
    #[test]
    fn zit_recorded_skill_needs_a_matching_digest_and_regular_file() {
        use super::super::manifest_item::ManifestItem;
        let t = TempDir::new("skill-ownership");
        for case in ["matching", "missing", "link"] {
            let path = t.join(case);
            let mut manifest = InstallManifest { path: t.join(&format!("{case}-manifest")), items: vec![
                ManifestItem { digest: if case == "missing" { None } else { Some("fnv1a64:af63dc4c8601ec8c".into()) }, ..ManifestItem::new(ItemKind::Skill, &path) }
            ] };
            if case == "link" {
                std::fs::write(t.join("target"), b"a").unwrap();
                std::os::unix::fs::symlink(t.join("target"), &path).unwrap();
            } else { std::fs::write(&path, b"a").unwrap(); }
            let mut out = Vec::new();
            write_skill(&path, Harness::Claude, &mut manifest, &mut out).unwrap();
            if case == "matching" {
                assert!(std::fs::read_to_string(&path).unwrap().starts_with("---\nname: ccting\n"));
            } else {
                assert_eq!(std::fs::read(&path).unwrap(), b"a");
                assert!(String::from_utf8(out).unwrap().contains("skipped"));
                if case == "link" { assert!(std::fs::symlink_metadata(&path).unwrap().file_type().is_symlink()); }
            }
        }
    }

    #[test]
    fn zit_writes_the_named_skill_and_leaves_a_foreign_one() {
        let t = TempDir::new("write-skill");
        let mut manifest = InstallManifest { path: t.join("state/install.json"), items: Vec::new() };
        let path = t.join("home/.claude/skills/ccting/SKILL.md");
        let mut out = Vec::new();
        write_skill(&path, Harness::Claude, &mut manifest, &mut out).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.starts_with("---\nname: ccting\n"));
        assert!(text.contains(&format!("`{} init`", shared::PROGRAM_NAME)) && !text.contains("{program}"));
        let skill = manifest.items.iter().find(|item| item.kind == ItemKind::Skill).unwrap();
        assert_eq!((skill.path.clone(), skill.harness), (path.clone(), Some(Harness::Claude)));
        let foreign = t.join("home/.cursor/skills/ccting/SKILL.md");
        std::fs::create_dir_all(foreign.parent().unwrap()).unwrap();
        std::fs::write(&foreign, "theirs").unwrap();
        write_skill(&foreign, Harness::Cursor, &mut manifest, &mut out).unwrap();
        assert_eq!(std::fs::read_to_string(&foreign).unwrap(), "theirs");
        assert!(String::from_utf8(out).unwrap().contains("skipped the cursor skill"));
    }
}
