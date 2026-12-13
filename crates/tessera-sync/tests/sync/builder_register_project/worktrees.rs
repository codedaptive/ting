use super::*;

pub(super) fn registration_worktrees(name: &str) -> (crate::support::TempTree, std::path::PathBuf, std::path::PathBuf) {
    use crate::support::{git, temp_tree, write};

    let tree = temp_tree(name);
    let main = tree.root.join("main");
    std::fs::create_dir_all(&main).unwrap();
    git(&main, &["init", "-q"]);
    write(&main, "a.rs", "pub fn base_marker() {}\n");
    git(&main, &["add", "."]);
    git(&main, &["commit", "-q", "-m", "base"]);
    git(&main, &["worktree", "add", "-q", "--detach", "../wt", "HEAD"]);
    let main = std::fs::canonicalize(main).unwrap();
    let wt = std::fs::canonicalize(tree.root.join("wt")).unwrap();
    (tree, main, wt)
}

pub(super) fn index_base(main: &Path, vcs: &::repo_state_git::GitVcs) {
    let store = ::store_handle::Store::open_writer(&::store_location::database_path(main)).unwrap();
    let opts = ::index_types::IndexOptions {
        indexed_at: Some(1_000), threads: 1, files_per_batch: 1, git: Some(vcs),
        ..::index_types::IndexOptions::default()
    };
    let result = ::index_build::index_repo(main, &store, &opts, &mut ::index_search::NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert_eq!(store.metadata(::index_git::INDEXED_AT_COMMIT_KEY).unwrap(), Some(crate::support::git(main, &["rev-parse", "HEAD"])));
    store.close().unwrap();
}

pub(super) fn assert_overlay_builds(main: &Path, wt: &Path, vcs: &::repo_state_git::GitVcs) {
    use ::store_overlay::LayeredStore;
    use ::store_handle::Store;
    let base_db = ::store_location::database_path(main);
    let overlay_db = ::store_location::database_path(wt);
    let base = Store::open_reader(&base_db).unwrap();
    let revision = base.content_revision().unwrap();
    let commit = ::repo_state_git::Revision(base.metadata(::index_git::INDEXED_AT_COMMIT_KEY).unwrap().unwrap());
    let layer = LayeredStore::create(&overlay_db, Box::new(base)).unwrap();
    crate::support::write(wt, "a.rs", "pub fn worktree_marker() {}\n");
    let opts = ::index_types::IndexOptions {
        indexed_at: Some(1_000), threads: 1, files_per_batch: 1, git: Some(vcs),
        ..::index_types::IndexOptions::default()
    };
    let (handle, result) = ::index_overlay::build_overlay(layer, revision, vcs, wt, &commit, &opts, &mut |_| {}, None).unwrap();
    assert!(result.success, "{result:?}");
    assert!(!handle.nodes_by_name("worktree_marker").unwrap().is_empty());
    drop(handle);
    let reopened = LayeredStore::open(&overlay_db, Box::new(Store::open_reader(&base_db).unwrap())).unwrap().into_store();
    assert!(!reopened.nodes_by_name("worktree_marker").unwrap().is_empty());
}

pub(super) fn assert_first_layer(state: &Path, wt: &Path, main: &Path, kind: ProjectKind, vcs: &::repo_state_git::GitVcs) {
    let opts = RegisterOptions { kind: Some(kind), base: Some(main.to_str().unwrap().into()), ..RegisterOptions::default() };
    ::builder_registry::register_project_over(state, wt, &opts, vcs).unwrap();
    let layer = project_layer_of(state, wt).unwrap();
    assert_eq!(layer.root, wt.to_str().unwrap());
    assert_eq!(layer.kind, kind);
    assert_eq!(layer.base, main.to_str().unwrap());
    assert!(!::store_location::database_path(wt).exists());
    assert!(!copy_in_applies(state, wt));
}

pub(super) fn seeded_first_layer(kind: ProjectKind) {
    let (tree, main, wt) = registration_worktrees("registry-seeded-first-layer");
    let state = tree.root.join("state");
    let vcs = ::repo_state_git::GitVcs::default();
    index_base(&main, &vcs);
    let seeded = ::builder_seed::seed_from_sibling(&wt, &main, None, None).unwrap();
    assert!(::store_location::database_path(&wt).is_file());
    register_project(&state, &wt, &RegisterOptions {
        seeded: true, seed_nonce: Some(seeded.nonce), ..RegisterOptions::default()
    }).unwrap();
    let ignore = ::store_location::index_dir(&wt).join(".gitignore");
    let ignore_before = std::fs::read(&ignore).unwrap();
    assert_first_layer(&state, &wt, &main, kind, &vcs);
    assert_eq!(std::fs::read(ignore).unwrap(), ignore_before);
    if kind == ProjectKind::Overlay {
        assert_overlay_builds(&main, &wt, &vcs);
    }
}

pub(super) fn seeded_first_layer_cases(cases: &mut crate::Cases) {
    for (name, kind) in [
        ("seeded_overlay", ProjectKind::Overlay),
        ("seeded_index", ProjectKind::Index),
    ] {
        cases.check(name, move || {
            seeded_first_layer(kind);
        });
    }
}
