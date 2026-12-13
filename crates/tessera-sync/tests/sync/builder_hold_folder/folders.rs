use super::*;

pub(super) fn cases(cases: &mut crate::Cases) {
    cases.check("zit_two_folders_are_held_and_watched_independently", move || {
        let tree = temp_tree("hold-folder-watched");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        let root = repo.to_str().unwrap();
        let guard = client(&tree.root.join("state"), true);
        let client = guard.client.as_ref().unwrap();
        for folder in [None, ALT] {
            init_and_hold(client, root, folder);
        }
        let default = database_path(&repo);
        let alternate = database_path_in(&repo, ALT);
        assert_ne!(default, alternate);
        assert!(default.is_file());
        assert!(alternate.is_file());
        for folder in [None, ALT] {
            assert!(wait_for(|| client.freshness_in(root, folder).is_some_and(|f| f.watching)), "{folder:?}");
        }
    });

    cases.check("zit_sync_updates_each_folders_index", move || {
        let tree = temp_tree("hold-folder-sync");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        let root = repo.to_str().unwrap();
        let guard = client(&tree.root.join("state"), false);
        let client = guard.client.as_ref().unwrap();
        for folder in [None, ALT] {
            init_and_hold(client, root, folder);
        }
        write(&repo, "src/new.rs", "pub fn new_file() {}\n");
        for folder in [None, ALT] {
            client.sync_result_in(root, folder).unwrap();
            assert!(has_file(&repo, folder, "src/new.rs"), "{folder:?}");
        }
    });

    cases.check("zit_rebuild_walk_skips_index_folders_without_gitignore", move || {
        let tree = temp_tree("hold-folder-walk");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        let root = repo.to_str().unwrap();
        let guard = client(&tree.root.join("state"), false);
        let client = guard.client.as_ref().unwrap();
        for folder in [None, ALT] {
            init_and_hold(client, root, folder);
        }
        write(&repo, "cg-alt/stray.rs", "pub fn stray() {}\n");
        write(&repo, &format!("{DEFAULT_INDEX_DIR}/stray.rs"), "pub fn stray_default() {}\n");
        assert!(client.index_in(root, None, false).unwrap().success);
        assert!(!has_file(&repo, None, "cg-alt/stray.rs"));
        assert!(!has_file(&repo, None, &format!("{DEFAULT_INDEX_DIR}/stray.rs")));
        // Without its `.gitignore`, only the walk's own folder skip keeps `cg-alt/` out of the cg-alt index (rule 39).
        std::fs::remove_file(repo.join("cg-alt/.gitignore")).unwrap();
        assert!(client.index_in(root, ALT, false).unwrap().success);
        let store = Store::open_reader(&database_path_in(&repo, ALT)).unwrap();
        assert!(store.all_files().unwrap().iter().all(|file|
            !file.path.starts_with("cg-alt/") && !file.path.starts_with(&format!("{DEFAULT_INDEX_DIR}/"))));
        assert!(store.file_by_path("src/a.rs").unwrap().is_some());
    });

    cases.check("zit_old_client_forms_use_the_default_folder", move || {
        let tree = temp_tree("hold-folder-default-wire");
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        let root = repo.to_str().unwrap();
        let guard = client(&tree.root.join("state"), false);
        let client = guard.client.as_ref().unwrap();
        assert!(matches!(client.init_in(root, None).unwrap(), InitAnswer::Built { .. }));
        assert_eq!(client.ensure(root, None), EnsureOutcome::Ready { root: root.into() });
        client.caught_up(root);
        assert!(wait_for(|| client.freshness_in(root, None).is_some()));
        client.release_in(root, None);
        assert!(client.freshness(root).is_none());
        assert_eq!(client.ensure_in(root, None, None), EnsureOutcome::Ready { root: root.into() });
        client.caught_up_in(root, None);
        assert!(wait_for(|| client.freshness(root).is_some()));
        client.release(root);
        assert!(client.freshness_in(root, None).is_none());
    });

    cases.check("zit_layer_uses_the_same_folder_for_its_base", move || {
        let tree = temp_tree("hold-folder-layer");
        let base = tree.root.join("base");
        write(&base, "src/a.rs", "pub fn a() {}\n");
        git(&base, &["init", "-q"]);
        git(&base, &["add", "."]);
        git(&base, &["commit", "-q", "-m", "base"]);
        git(&base, &["worktree", "add", "-q", "--detach", "../layer", "HEAD"]);
        let layer = std::fs::canonicalize(tree.root.join("layer")).unwrap();
        let state = tree.root.join("state");
        let guard = client(&state, false);
        let client = guard.client.as_ref().unwrap();
        init_and_hold(client, base.to_str().unwrap(), None);
        assert!(!database_path_in(&base, ALT).exists());
        let root = layer.to_str().unwrap();
        client.register_in(root, base.to_str().unwrap(), ProjectKind::Overlay, None).unwrap();
        assert_eq!(client.ensure_in(root, None, None), EnsureOutcome::Ready { root: root.into() });
        client.caught_up_in(root, None);
        assert!(matches!(client.layer_ready_in(&state, &layer, None), LayerReadiness::Current));
        let answer = client.layer_ready_in(&state, &layer, ALT);
        let LayerReadiness::NotCurrent(reason) = answer else { panic!("expected a missing base: {answer:?}") };
        assert_eq!(reason, format!("no index at {}", database_path_in(&base, ALT).display()));
        assert!(!database_path_in(&base, ALT).exists());
    });

    release_cases(cases);
}
