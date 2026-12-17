// codechi:test rit
mod integration {
    use super::super::{
        install_env::InstallEnv, install_manifest::InstallManifest, item_kind::ItemKind, load_manifest::load_manifest,
        manifest_item::ManifestItem, place_binary::place_binary, test_support::test_env,
    };
    use shared::test_support::TempDir;
    use shared::PROGRAM_NAME;
    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    fn setup(t: &TempDir) -> (InstallEnv, InstallManifest) {
        std::fs::create_dir(t.join("home")).unwrap();
        std::fs::write(t.join("exe"), b"v1").unwrap();
        let env = test_env(t.join("home"), t.join("home"), t.join("exe"));
        (env, InstallManifest { path: t.join("state/install.json"), items: Vec::new() })
    }

    #[test]
    fn zit_changed_binary_is_not_replaced() {
        let t = TempDir::new("changed-binary");
        let (env, mut manifest) = setup(&t);
        let target = t.join("home/.local/bin").join(PROGRAM_NAME);
        let mut out = Vec::new();
        place_binary(&env, false, &mut manifest, &mut out).unwrap();
        assert_eq!(manifest.items.iter().find(|i| i.kind == ItemKind::Binary).unwrap().digest.as_deref(), Some("fnv1a64:08cf0b07b5709128"));
        std::fs::write(&target, b"edited").unwrap();
        std::fs::write(&env.current_exe, b"v2").unwrap();
        out.clear();
        place_binary(&env, false, &mut manifest, &mut out).unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"edited");
        assert!(String::from_utf8(out).unwrap().contains("skipped"));
    }

    #[test]
    fn zit_running_binary_gets_a_digest() {
        // The kept branch is reached only when the target is recorded with its current digest, so the item is
        // pre-set in memory alone: the saved manifest can then come only from place_binary's own record.
        let t = TempDir::new("running-binary");
        let (mut env, mut manifest) = setup(&t);
        let target = t.join("home/.local/bin").join(PROGRAM_NAME);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(&target, b"foobar").unwrap();
        env.current_exe = target.clone();
        manifest.items.push(ManifestItem { digest: Some("fnv1a64:85944171f73967e8".into()), ..ManifestItem::new(ItemKind::Binary, &target) });
        let mut out = Vec::new();
        assert_eq!(place_binary(&env, false, &mut manifest, &mut out).unwrap(), Some(target.clone()));
        assert!(String::from_utf8(out).unwrap().contains("it is the running binary"));
        let saved = load_manifest(&t.join("state/install.json")).unwrap().unwrap();
        let expected = ManifestItem { digest: Some("fnv1a64:85944171f73967e8".into()), ..ManifestItem::new(ItemKind::Binary, &target) };
        assert_eq!(saved.items, [expected]);
    }

    #[cfg(unix)]
    #[test]
    fn zit_places_an_executable_copy_and_replaces_only_its_own() {
        let t = TempDir::new("place-binary");
        let (env, mut manifest) = setup(&t);
        let target = t.join("home/.local/bin").join(PROGRAM_NAME);
        let mut out = Vec::new();
        assert_eq!(place_binary(&env, false, &mut manifest, &mut out).unwrap(), Some(target.clone()));
        assert_eq!(std::fs::read(&target).unwrap(), b"v1");
        assert_eq!(std::fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o755);
        let kinds: Vec<_> = manifest.items.iter().map(|item| (item.kind, item.path.clone())).collect();
        assert_eq!(kinds, [(ItemKind::Dir, t.join("home/.local")), (ItemKind::Dir, t.join("home/.local/bin")), (ItemKind::Binary, target.clone())]);
        std::fs::write(t.join("exe"), b"v2").unwrap();
        assert_eq!(place_binary(&env, false, &mut manifest, &mut out).unwrap(), Some(target.clone()));
        assert_eq!(std::fs::read(&target).unwrap(), b"v2");
        assert_eq!(std::fs::read_dir(t.join("home/.local/bin")).unwrap().count(), 1);
        assert!(String::from_utf8(out).unwrap().contains(&format!("placed {}", target.display())));
    }

    #[test]
    fn zit_skips_no_place_and_a_target_it_did_not_place() {
        let t = TempDir::new("place-binary-skip");
        let (env, mut manifest) = setup(&t);
        let mut out = Vec::new();
        assert_eq!(place_binary(&env, true, &mut manifest, &mut out).unwrap(), None);
        assert!(!t.join("home/.local").exists());
        std::fs::create_dir_all(t.join("home/.local/bin")).unwrap();
        std::fs::write(t.join("home/.local/bin").join(PROGRAM_NAME), b"foreign").unwrap();
        assert_eq!(place_binary(&env, false, &mut manifest, &mut out).unwrap(), None);
        assert_eq!(std::fs::read(t.join("home/.local/bin").join(PROGRAM_NAME)).unwrap(), b"foreign");
        assert!(manifest.items.is_empty());
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("--no-place") && text.contains("was not placed by install"));
    }
}
