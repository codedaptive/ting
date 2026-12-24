// codechi:test zit
use std::path::{Path, PathBuf};

use ::builder::registry::{project_layer_of, ProjectKind};
use ::store::{
    location::{database_path, database_path_in, is_initialized},
    schema::{STORE_KIT_ID, STORE_SCHEMA_VERSION},
    Store, StoreError,
};
use serde_json::json;

use crate::builder_service_support::{in_process, in_process_with, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write, TempTree};

fn worktrees(name: &str) -> (TempTree, PathBuf, PathBuf) {
    let tree = temp_tree(name);
    let source = tree.root.join("source");
    let target = tree.root.join("target");
    std::fs::create_dir(&source).unwrap();
    git(&source, &["init", "-q"]);
    write(&source, "file.rs", "fn fixture() {}\n");
    git(&source, &["add", "."]);
    git(&source, &["commit", "-q", "-m", "fixture"]);
    git(&source, &["worktree", "add", "-q", "--detach", "../target"]);
    (tree, source, target)
}

fn index_in(root: &Path, folder: Option<&str>) {
    let path = database_path_in(root, folder);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let store = Store::open_writer(&path).unwrap();
    store.finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
    store.close().unwrap();
}

fn index(root: &Path) {
    index_in(root, None);
    assert!(is_initialized(root));
}

fn set_old_version(root: &Path) {
    assert_eq!(rusqlite::Connection::open(database_path(root)).unwrap().execute(
        "UPDATE \"_storagekit_migrations\" SET \"version\" = ?1 WHERE \"kit_id\" = ?2",
        rusqlite::params![STORE_SCHEMA_VERSION - 1, STORE_KIT_ID],
    ).unwrap(), 1);
    assert!(Store::needs_rebuild(&database_path(root)));
}

fn ensure_cold_build(state: &Path, target: &Path) {
    assert!(project_layer_of(state, target).is_none());
    let (mut wire, jobs, serving) = in_process(state);
    let root = target.to_str().unwrap();
    let reply = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["result"], json!({ "kind": "building", "root": root }));
    assert!(jobs.wait_ended_ok("cold-build", root), "{:?}", jobs.all());
    wire.close();
    serving.join().unwrap();
}

fn assert_overlay(state: &Path, target: &Path, source: &Path) {
    let layer = project_layer_of(state, target).unwrap();
    assert_eq!(layer.kind, ProjectKind::Overlay);
    assert_eq!(PathBuf::from(layer.base), source.canonicalize().unwrap());
}

fn assert_layer_index(target: &Path) {
    let error = Store::open_reader(&database_path(target)).err();
    assert!(matches!(error, Some(StoreError::OverlayNeedsBase { .. })), "{error:?}");
}

fn assert_full_index(state: &Path, target: &Path) {
    assert!(project_layer_of(state, target).is_none());
    let store = Store::open_reader(&database_path(target)).unwrap();
    assert_eq!(store.schema_version().unwrap(), STORE_SCHEMA_VERSION);
    store.close().unwrap();
}

#[test]
fn zit_preswitch_worktree_becomes_overlay_over_main() {
    let (tree, source, target) = worktrees("preswitch-main-overlay");
    index(&source);
    let base = Store::open_writer(&database_path(&source)).unwrap();
    base.set_metadata(::index::INDEXED_AT_COMMIT_KEY, &git(&source, &["rev-parse", "HEAD"]), 1).unwrap();
    base.close().unwrap();
    index(&target);
    set_old_version(&target);
    let base_before = std::fs::read(database_path(&source)).unwrap();
    let state = tree.root.join("state");

    let root = target.to_str().unwrap();
    let end = format!(" job end cold-build {root} ok");
    let db = database_path(&target);
    let (send, ends) = std::sync::mpsc::channel();
    let (mut wire, _, serving) = in_process_with(&state, |options| {
        options.job_log = std::sync::Arc::new(move |line| {
            if line.ends_with(&end) {
                let runner = std::thread::current();
                let lane = runner.name().unwrap().split('-').nth(2).unwrap();
                let _ = send.send((lane.to_owned(), db.exists()));
            }
        });
    });
    let reply = wire.request("ensure", json!({ "projectPath": root }));
    assert_eq!(reply["result"], json!({ "kind": "building", "root": root }));
    assert_eq!(ends.recv_timeout(EVENT_HANG_GUARD).unwrap(), ("Base".into(), true));
    assert_eq!(ends.recv_timeout(EVENT_HANG_GUARD).unwrap(), ("Overlay".into(), true));
    wire.close();
    serving.join().unwrap();

    assert_overlay(&state, &target, &source);
    assert_layer_index(&target);
    assert_eq!(std::fs::read(database_path(&source)).unwrap(), base_before);
}

#[test]
fn zit_preswitch_worktree_registers_while_main_index_is_old() {
    let (tree, source, target) = worktrees("preswitch-old-main");
    index(&source);
    set_old_version(&source);
    index(&target);
    set_old_version(&target);
    let state = tree.root.join("state");
    let (mut wire, jobs, serving) = in_process(&state);
    let target_root = target.to_str().unwrap();
    let source_root = source.to_str().unwrap();

    let reply = wire.request("ensure", json!({ "projectPath": target_root }));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["result"], json!({ "kind": "building", "root": target_root }));
    let end = format!(" job end cold-build {target_root} ");
    assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.contains(&end))), "{:?}", jobs.all());
    assert!(jobs.ended_ok("cold-build", target_root), "{:?}", jobs.all());
    assert_overlay(&state, &target, &source);
    assert!(Store::needs_rebuild(&database_path(&target)));

    let reply = wire.request("ensure", json!({ "projectPath": source_root }));
    assert_eq!(reply["ok"], true);
    assert_eq!(reply["result"], json!({ "kind": "building", "root": source_root }));
    assert!(jobs.wait_ended_ok("cold-build", source_root), "{:?}", jobs.all());

    let success = format!("{end}ok");
    assert!(
        jobs.wait_for(|lines| lines.iter().filter(|line| line.ends_with(&success)).count() == 2),
        "{:?}",
        jobs.all()
    );
    assert_layer_index(&target);
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_preswitch_worktree_without_main_index_in_same_folder_rebuilds_full_index() {
    let mut failed = Vec::new();
    for (name, main_folder) in [("no-index", None), ("other-folder", Some("cg-alt"))] {
        let result = std::panic::catch_unwind(|| {
            let (tree, source, target) = worktrees(&format!("preswitch-{name}"));
            if let Some(folder) = main_folder {
                index_in(&source, Some(folder));
                assert!(!database_path(&source).exists());
            }
            index(&target);
            set_old_version(&target);
            let state = tree.root.join("state");
            ensure_cold_build(&state, &target);
            assert_full_index(&state, &target);
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn zit_preswitch_main_rebuilds_full_index_not_overlay_over_linked_worktree() {
    let (tree, source, target) = worktrees("preswitch-main-not-overlay");
    index(&source);
    set_old_version(&source);
    index(&target);
    let state = tree.root.join("state");

    ensure_cold_build(&state, &source);

    assert_full_index(&state, &source);
}
