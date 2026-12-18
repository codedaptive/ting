// codechi:test rit
//! Folder-scoped holds through a client and a real builder child.

use std::path::Path;

use ::builder::registry::ProjectKind;
use ::builder::{EnsureOutcome, InitAnswer};
use ::builder_process::{BuilderClient, LayerReadiness};
use ::store::location::{database_path, database_path_in, DEFAULT_INDEX_DIR};
use ::store::Store;

use crate::builder_process_support::{client_options, wait_for, BUILDER_NO_WATCH, LIMIT};
use crate::support::{git, temp_tree, write};
use crate::test_client::TestClient;

const ALT: Option<&str> = Some("cg-alt");

fn client(state: &Path, watch: bool) -> TestClient {
    let mut options = client_options(state, LIMIT);
    if !watch {
        options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    }
    TestClient::start(options)
}

fn init_and_hold(client: &BuilderClient, root: &str, folder: Option<&str>) {
    let answer = client.init_in(root, folder).unwrap();
    assert!(matches!(answer, InitAnswer::Built { .. }), "{folder:?}: {answer:?}");
    assert_eq!(client.ensure_in(root, None, folder), EnsureOutcome::Ready { root: root.into() });
    client.caught_up_in(root, folder);
}

fn has_file(root: &Path, folder: Option<&str>, path: &str) -> bool {
    Store::open_reader(&database_path_in(root, folder)).unwrap().file_by_path(path).unwrap().is_some()
}

#[test]
fn zit_two_folders_are_held_and_watched_independently() {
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
}

#[test]
fn zit_sync_updates_each_folders_index() {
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
}

macro_rules! release_case {
    ($name:ident, $released:expr, $remaining:expr) => {
        #[test]
        fn $name() {
            let tree = temp_tree(stringify!($name));
            let repo = tree.root.join("repo");
            write(&repo, "src/a.rs", "pub fn a() {}\n");
            let root = repo.to_str().unwrap();
            let guard = client(&tree.root.join("state"), false);
            let client = guard.client.as_ref().unwrap();
            for folder in [None, ALT] {
                init_and_hold(client, root, folder);
                assert!(wait_for(|| client.freshness_in(root, folder).is_some()), "{folder:?}");
            }
            client.release_in(root, $released);
            assert!(client.freshness_in(root, $released).is_none());
            assert!(client.freshness_in(root, $remaining).is_some());
            write(&repo, "src/after_release.rs", "pub fn after_release() {}\n");
            client.sync_result_in(root, $remaining).unwrap();
            assert!(has_file(&repo, $remaining, "src/after_release.rs"));
            assert!(!has_file(&repo, $released, "src/after_release.rs"));
        }
    };
}
release_case!(zit_release_named_keeps_default, ALT, None);
release_case!(zit_release_default_keeps_named, None, ALT);

#[test]
fn zit_rebuild_walk_skips_index_folders_without_gitignore() {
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
}

#[test]
fn zit_named_watcher_skips_its_folder_but_syncs_source() {
    let tree = temp_tree("hold-folder-watch-skip");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let root = repo.to_str().unwrap();
    let guard = client(&tree.root.join("state"), true);
    let client = guard.client.as_ref().unwrap();
    init_and_hold(client, root, ALT);
    assert!(wait_for(|| client.freshness_in(root, ALT).is_some_and(|f| f.watching)));
    std::fs::remove_file(repo.join("cg-alt/.gitignore")).unwrap();
    write(&repo, "cg-alt/stray2.rs", "pub fn stray2() {}\n");
    write(&repo, "src/w.rs", "pub fn watched() {}\n");
    assert!(wait_for(|| has_file(&repo, ALT, "src/w.rs")), "watcher did not sync src/w.rs");
    assert!(!has_file(&repo, ALT, "cg-alt/stray2.rs"));
    let fresh = client.freshness_in(root, ALT).unwrap();
    assert!(!fresh.pending_files.iter().any(|path| path == "cg-alt/stray2.rs"), "{fresh:?}");
}

#[test]
fn zit_old_client_forms_use_the_default_folder() {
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
}

#[test]
fn zit_layer_uses_the_same_folder_for_its_base() {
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
    assert!(wait_for(|| client.ensure_in(root, None, None) == EnsureOutcome::Ready { root: root.into() }), "rule 10: layer did not become ready");
    client.caught_up_in(root, None);
    assert!(matches!(client.layer_ready_in(&state, &layer, None), LayerReadiness::Current));
    let answer = client.layer_ready_in(&state, &layer, ALT);
    let LayerReadiness::NotCurrent(reason) = answer else { panic!("expected a missing base: {answer:?}") };
    assert_eq!(reason, format!("no index at {}", database_path_in(&base, ALT).display()));
    assert!(!database_path_in(&base, ALT).exists());
}
