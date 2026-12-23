// codechi:test rit
//! Overlay catch-up and builder wiring over real repositories and stores.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::builder::{read_layer_currency, EnsureOutcome};
use ::builder_process::LayerReadiness;
use ::index::overlay::{build_overlay, catch_up_overlay, sync_base, OverlayCurrency, OverlayError, FOLD_IN_KEY, LAYER_SCOPE_DIGEST_KEY, OVERLAY_BUILD_KEY};
use ::index::{index_repo, read_index_build_facts, IndexOptions, IndexPhase, IndexProgress, NoSearchSink, INDEXED_AT_COMMIT_KEY};
use ::repo_state::{GitVcs, Revision};
use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};
use ::store::location::{database_path, DEFAULT_INDEX_DIR};
use ::store::{LayeredStore, Store, StoreBatch};

use crate::builder_process_support::{client_options, wait_for, BUILDER_NO_WATCH};
use crate::builder_service_support::in_process;
use crate::support::{git, snapshot, temp_tree, write, TempTree};
use crate::test_client::TestClient;

fn options(vcs: &GitVcs) -> IndexOptions<'_> {
    IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1, resolve: false, git: Some(vcs), ..IndexOptions::default() }
}

struct Fixture {
    _tree: TempTree,
    state: PathBuf,
    base_root: PathBuf,
    worktree: PathBuf,
    base: Store,
    commit: String,
}

impl Fixture {
    fn new(name: &str, record_git: bool) -> Self {
        Self::with_index(name, record_git, true)
    }

    fn with_index(name: &str, record_git: bool, indexed: bool) -> Self {
        Self::with_calls(name, record_git, indexed, false)
    }

    fn with_calls(name: &str, record_git: bool, indexed: bool, calls: bool) -> Self {
        Self::with_base_files(name, record_git, indexed, calls, &[])
    }

    fn with_base_files(name: &str, record_git: bool, indexed: bool, calls: bool, extra: &[(&str, &str)]) -> Self {
        let tree = temp_tree(name);
        let base_root = tree.root.join("base");
        for (path, body) in [("edit.rs", "pub fn edit() {}\n"), ("delete.rs", "pub fn delete() {}\n"),
            ("dirty.rs", "pub fn dirty() {}\n"), ("keep.rs", "pub fn keep() {}\n")] {
            write(&base_root, path, body);
        }
        if calls {
            write(&base_root, "src/lib.rs", "#[path = \"../dirty.rs\"] mod dirty;\n#[path = \"../edit.rs\"] mod edit;\n#[path = \"../keep.rs\"] mod keep;\n");
            write(&base_root, "keep.rs", "use crate::dirty::dirty;\npub fn keep() { dirty(); }\n");
        }
        for (path, body) in extra {
            write(&base_root, path, body);
        }
        git(&base_root, &["init", "-q"]);
        write(&base_root, ".git/info/exclude", &format!("{DEFAULT_INDEX_DIR}/\n"));
        git(&base_root, &["add", "."]);
        git(&base_root, &["commit", "-q", "-m", "base"]);
        let commit = git(&base_root, &["rev-parse", "HEAD"]);
        let vcs = GitVcs::default();
        let base = Store::open_writer(&database_path(&base_root)).unwrap();
        let opts = IndexOptions { git: if record_git { Some(&vcs) } else { None }, resolve: calls, ..options(&vcs) };
        if indexed {
            assert!(index_repo(&base_root, &base, &opts, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        } else {
            base.set_metadata(INDEXED_AT_COMMIT_KEY, &commit, 1_000).unwrap();
        }
        let worktree = tree.root.join("worktree");
        git(&base_root, &["worktree", "add", "-q", "--detach", worktree.to_str().unwrap(), "HEAD"]);
        let state = tree.root.join("state");
        register_project_over(&state, &worktree, &RegisterOptions {
            base: Some(base_root.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay), ..RegisterOptions::default()
        }, &vcs).unwrap();
        Self { _tree: tree, state, base_root, worktree, base, commit }
    }

    fn change_worktree(&self) {
        land(&self.worktree);
        write(&self.worktree, "dirty.rs", "pub fn dirty_changed() {}\n");
    }

    fn base_reader(&self) -> Box<Store> {
        Box::new(Store::open_reader(self.base.path()).unwrap())
    }

    fn interrupted(&self) {
        let vcs = GitVcs::default();
        let layer = LayeredStore::create(&database_path(&self.worktree), self.base_reader()).unwrap();
        let cancel = AtomicBool::new(false);
        let mut progress = |p: &IndexProgress| {
            if matches!(p.phase, IndexPhase::Storing) && p.current == 1 {
                cancel.store(true, Ordering::SeqCst);
            }
        };
        let (handle, result) = build_overlay(layer, self.base.content_revision().unwrap(), &vcs, &self.worktree,
            &Revision(self.commit.clone()), &options(&vcs), &mut progress, Some(&cancel)).unwrap();
        assert!(result.cancelled && cancel.load(Ordering::SeqCst));
        assert_eq!(handle.metadata(OVERLAY_BUILD_KEY).unwrap().as_deref(), Some("1"));
    }
}

fn files(store: &Store) -> Vec<(String, String, ::shared::Language, u64, u32)> {
    let mut rows: Vec<_> = store.all_files().unwrap().into_iter().map(|f| (f.path, f.content_hash, f.language, f.size, f.node_count)).collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    rows
}

fn land(root: &Path) -> String {
    write(root, "edit.rs", "pub fn edited() {}\n");
    write(root, "add.rs", "pub fn added() {}\n");
    std::fs::remove_file(root.join("delete.rs")).unwrap();
    git(root, &["add", "-A"]);
    git(root, &["commit", "-q", "-m", "land"]);
    git(root, &["rev-parse", "HEAD"])
}

#[test]
fn zit_overlay_without_own_commit_reads_stale() {
    let f = Fixture::new("wire-no-own-commit", true);
    let path = database_path(&f.worktree);
    let layer = LayeredStore::create(&path, f.base_reader()).unwrap();
    layer.begin_index_job(1_000).unwrap();
    layer.write_batch_with_metadata(&StoreBatch::default(), &[
        (::store::schema::BASE_CONTENT_REVISION_KEY, &f.base.content_revision().unwrap().to_string()),
    ], 1_000).unwrap();
    layer.into_store().finish_index_job(&StoreBatch::default(), &[], 1_000).unwrap();
    let layer = LayeredStore::open_reader(&path, f.base_reader()).unwrap();
    assert_eq!(::index::overlay::overlay_currency_of(&layer).unwrap(), OverlayCurrency::Stale);
    assert_eq!(read_layer_currency(&f.state, &f.worktree).unwrap(), Some(OverlayCurrency::Stale));
}

fn current_over_unsettled(name: &str, incomplete: bool) -> Fixture {
    let f = Fixture::with_index(name, true, incomplete);
    let vcs = GitVcs::default();
    let layer = LayeredStore::create(&database_path(&f.worktree), f.base_reader()).unwrap();
    let (handle, result) = build_overlay(layer, f.base.content_revision().unwrap(), &vcs, &f.worktree,
        &Revision(f.commit.clone()), &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success);
    drop(handle);
    if incomplete {
        let revision = f.base.content_revision().unwrap();
        f.base.begin_index_job(2_000).unwrap();
        assert_eq!(f.base.content_revision().unwrap(), revision);
    }
    f
}

macro_rules! unsettled_base_case {
    ($name:ident, $incomplete:expr, $completion:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn zit_unsettled_currency_uses_the_layer_completion() {
                let f = current_over_unsettled(stringify!($name), $incomplete);
                let layer = LayeredStore::open_reader(&database_path(&f.worktree), f.base_reader()).unwrap();
                assert_eq!(layer.own_completion().unwrap(), ::store::IndexCompletion::Complete);
                assert_eq!(layer.completion().unwrap(), $completion);
                assert_eq!(::index::overlay::overlay_currency_of(&layer).unwrap(), OverlayCurrency::Current);
            }

            #[test]
            fn zit_unsettled_read_layer_currency_uses_the_layer_completion() {
                let f = current_over_unsettled(stringify!($name), $incomplete);
                assert_eq!(read_layer_currency(&f.state, &f.worktree).unwrap(), Some(OverlayCurrency::Current));
            }

            #[test]
            fn zit_unsettled_catch_up_keeps_a_current_layer() {
                let f = current_over_unsettled(stringify!($name), $incomplete);
                let path = database_path(&f.worktree);
                let before = std::fs::read(&path).unwrap();
                let vcs = GitVcs::default();
                let answer = catch_up_overlay(&path, f.base_reader(), &vcs, &f.worktree,
                    false, &options(&vcs), &mut |_| {}, None);
                assert!(answer.is_ok());
                let (handle, sync) = answer.unwrap();
                assert!(sync.is_none());
                drop(handle);
                assert_eq!(std::fs::read(&path).unwrap(), before);
            }

            #[test]
            fn zit_unsettled_sync_paths_uses_the_layer_completion() {
                let f = current_over_unsettled(stringify!($name), $incomplete);
                let handle = LayeredStore::open(&database_path(&f.worktree), f.base_reader()).unwrap().into_store();
                let count = handle.write_count().unwrap();
                write(&f.worktree, "edit.rs", "pub fn newly_edited() {}\n");
                let changes = ::watcher::ChangeSet { changed: vec!["edit.rs".into()], ..Default::default() };
                let vcs = GitVcs::default();
                let result = ::index::sync_paths(&f.worktree, &handle, &changes, &options(&vcs),
                    None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
                assert!(result.success);
                assert_eq!(result.files_checked, 1);
                assert_eq!(handle.write_count().unwrap(), count + 1);
                assert_eq!(handle.own_completion().unwrap(), ::store::IndexCompletion::Complete);
                assert_eq!(handle.completion().unwrap(), $completion);
                // Rule 52: a sync that writes no row sets no mark and raises no count; it may still move `revision`.
                let before = (handle.content_revision().unwrap(), handle.write_count().unwrap());
                let result = ::index::sync_paths(&f.worktree, &handle, &Default::default(), &options(&vcs),
                    None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
                assert!(result.success);
                assert_eq!(result.files_checked, 0);
                assert_eq!(handle.own_completion().unwrap(), ::store::IndexCompletion::Complete);
                assert_eq!((handle.content_revision().unwrap(), handle.write_count().unwrap()), before);
            }
        }
    };
}
unsettled_base_case!(incomplete_base, true, ::store::IndexCompletion::Incomplete);
unsettled_base_case!(unrecorded_base, false, ::store::IndexCompletion::Unrecorded);

#[test]
fn zit_unsettled_refresh_over_incomplete_base_never_takes_a_pin() {
    let f = Fixture::new("refresh-incomplete", true);
    f.change_worktree();
    let existing = database_path(&f.worktree);
    let vcs = GitVcs::default();
    let layer = LayeredStore::create(&existing, f.base_reader()).unwrap();
    let (handle, result) = build_overlay(layer, f.base.content_revision().unwrap(), &vcs, &f.worktree,
        &Revision(f.commit.clone()), &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success);
    assert!(handle.nodes_by_file("edit.rs").unwrap().iter().any(|node| node.name == "edited"));
    let before_rows = snapshot(&handle);
    drop(handle);
    let layer = LayeredStore::open_reader(&existing, f.base_reader()).unwrap();
    let before_pin = layer.own_metadata(::store::schema::BASE_CONTENT_REVISION_KEY).unwrap();
    assert!(before_pin.is_some());
    assert_eq!(layer.own_completion().unwrap(), ::store::IndexCompletion::Complete);
    drop(layer);
    f.base.begin_index_job(2_000).unwrap();
    let before = std::fs::read(&existing).unwrap();
    for path in [&existing, &f._tree.root.join("missing.db")] {
        let answer = catch_up_overlay(path, f.base_reader(), &vcs, &f.worktree,
            true, &options(&vcs), &mut |_| {}, None);
        assert!(matches!(answer, Err(OverlayError::BaseMoving)));
        if path == &existing {
            assert_eq!(std::fs::read(path).unwrap(), before);
            let layer = LayeredStore::open_reader(path, f.base_reader()).unwrap();
            assert_eq!(layer.own_metadata(::store::schema::BASE_CONTENT_REVISION_KEY).unwrap(), before_pin);
            assert_eq!(layer.own_completion().unwrap(), ::store::IndexCompletion::Complete);
            assert_eq!(snapshot(&layer.into_store()), before_rows);
        } else {
            assert!(!path.exists());
        }
    }
}

#[test]
fn zit_rebuild_cut_after_clear_leaves_layer_incomplete() {
    let f = Fixture::new("rebuild-cut-after-clear", true);
    f.change_worktree();
    let path = database_path(&f.worktree);
    let vcs = GitVcs::default();
    let layer = LayeredStore::create(&path, f.base_reader()).unwrap();
    let (handle, result) = build_overlay(layer, f.base.content_revision().unwrap(), &vcs, &f.worktree,
        &Revision(f.commit.clone()), &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success);
    drop(handle);
    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.execute_batch("CREATE TABLE test_cleared (value INTEGER);
        CREATE TRIGGER test_after_clear AFTER DELETE ON project_metadata
        WHEN OLD.key = 'base_content_revision'
        BEGIN INSERT INTO test_cleared VALUES (1); END;
        CREATE TRIGGER test_cut_before_build BEFORE INSERT ON project_metadata
        WHEN NEW.key = 'index_incomplete' AND EXISTS (SELECT 1 FROM test_cleared)
        BEGIN SELECT RAISE(FAIL, 'cut after clear'); END;").unwrap();
    raw.execute("DELETE FROM project_metadata WHERE key = 'indexed_dirty_paths'", []).unwrap();
    drop(raw);
    let result = catch_up_overlay(&path, f.base_reader(), &vcs, &f.worktree,
        true, &options(&vcs), &mut |_| {}, None);
    assert!(result.is_err());
    let raw = rusqlite::Connection::open(&path).unwrap();
    assert_eq!(raw.query_row("SELECT count(*) FROM test_cleared", [], |row| row.get::<_, i64>(0)).unwrap(), 1);
    raw.execute("INSERT INTO project_metadata (key, value, updated_at) VALUES ('base_content_revision', ?1, 1000)",
        [f.base.content_revision().unwrap().to_string()]).unwrap();
    raw.execute("INSERT INTO project_metadata (key, value, updated_at) VALUES (?1, ?2, 1000)",
        [::store::schema::BASE_CONTENT_EPOCH_KEY.to_string(),
            f.base.metadata(::store::schema::CONTENT_EPOCH_KEY).unwrap().unwrap()]).unwrap();
    drop(raw);
    let layer = LayeredStore::open_reader(&path, f.base_reader()).unwrap();
    assert_eq!(layer.own_completion().unwrap(), ::store::IndexCompletion::Incomplete);
    drop(layer);
    let raw = rusqlite::Connection::open(&path).unwrap();
    raw.execute_batch("DROP TRIGGER test_cut_before_build; DROP TRIGGER test_after_clear; DROP TABLE test_cleared;").unwrap();
    drop(raw);
    let (handle, result) = catch_up_overlay(&path, f.base_reader(), &vcs, &f.worktree,
        false, &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.unwrap().success);
    assert_eq!(handle.own_completion().unwrap(), ::store::IndexCompletion::Complete);
}

#[test]
fn zit_writer_open_finishes_a_stopped_overlay_build() {
    let f = Fixture::new("wire-writer", true);
    f.change_worktree();
    f.interrupted();
    let vcs = GitVcs::default();
    let fresh = LayeredStore::create(&f._tree.root.join("fresh.db"), f.base_reader()).unwrap();
    let (fresh, result) = build_overlay(fresh, f.base.content_revision().unwrap(), &vcs, &f.worktree,
        &Revision(f.commit.clone()), &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success);
    let (wire, _, serving) = in_process(&f.state);
    let root = f.worktree.to_str().unwrap();
    let wire = std::cell::RefCell::new(wire);
    assert!(wait_for(|| wire.borrow_mut().request("ensure", serde_json::json!({"projectPath": root}))["result"]["kind"] == "ready"), "rule 10: layer did not become ready");
    let mut wire = wire.into_inner();
    let layer = LayeredStore::open_reader(&database_path(&f.worktree), f.base_reader()).unwrap().into_store();
    assert!(layer.metadata(OVERLAY_BUILD_KEY).unwrap().unwrap_or_default().is_empty());
    assert_eq!(files(&layer), files(&fresh));
    wire.close();
    serving.join().unwrap();
}

#[test]
fn zit_reader_over_a_marked_overlay_asks_the_builder_then_reads_current() {
    let f = Fixture::new("wire-reader", true);
    f.change_worktree();
    f.interrupted();
    let mut opts = client_options(&f.state, Duration::from_secs(20));
    opts.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    let guard = TestClient::start(opts);
    let client = guard.client.as_ref().unwrap();
    let root = f.worktree.to_str().unwrap();
    assert!(wait_for(|| client.ensure(root, None) == EnsureOutcome::Ready { root: root.into() }), "rule 10: layer did not become ready");
    client.caught_up(root);
    let layer = LayeredStore::open(&database_path(&f.worktree), f.base_reader()).unwrap().into_store();
    layer.set_metadata(OVERLAY_BUILD_KEY, "1", 1_000).unwrap();
    drop(layer);
    assert_eq!(read_layer_currency(&f.state, &f.worktree).unwrap(), Some(OverlayCurrency::Marked));
    assert_eq!(client.layer_ready(&f.state, &f.worktree), LayerReadiness::Current);
    assert_eq!(read_layer_currency(&f.state, &f.worktree).unwrap(), Some(OverlayCurrency::Current));
}

#[test]
fn zit_reader_with_no_builder_reports_not_current() {
    let f = Fixture::new("wire-no-builder", true);
    f.change_worktree();
    f.interrupted();
    let guard = TestClient::start(client_options(&f.state, Duration::from_secs(20)));
    let client = guard.client.as_ref().unwrap();
    assert!(matches!(client.layer_ready(&f.state, &f.worktree), LayerReadiness::NotCurrent(_)));
    let layer = LayeredStore::open_reader(&database_path(&f.worktree), f.base_reader()).unwrap().into_store();
    assert_eq!(layer.metadata(OVERLAY_BUILD_KEY).unwrap().as_deref(), Some("1"));
}

macro_rules! base_sync_case {
    ($name:ident, $git:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn zit_base_sync_folds_changed_paths_and_syncs_whole_tree_without_a_revision() {
                let f = Fixture::new(stringify!($name), $git);
                let keep = f.base.file_by_path("keep.rs").unwrap();
                let head = land(&f.base_root);
                let vcs = GitVcs::default();
                let result = sync_base(&f.base_root, &f.base, &mut None, &vcs, &options(&vcs), &mut |_| {}, None).unwrap();
                // seed_catch_up_fold asserts files_checked (fold versus whole-tree sync) and covers an uncommitted edit.
                assert!(result.success, "{result:?}");
                assert_eq!(result.added, ["add.rs"]);
                assert_eq!(result.modified, ["edit.rs"]);
                assert_eq!(result.removed, ["delete.rs"]);
                assert_eq!(f.base.file_by_path("keep.rs").unwrap(), keep);
                assert_eq!(f.base.metadata(INDEXED_AT_COMMIT_KEY).unwrap(), Some(head));
                let cold = Store::open_writer(&f._tree.root.join("cold.db")).unwrap();
                assert!(index_repo(&f.base_root, &cold, &options(&vcs), &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
                assert_eq!(snapshot(&f.base), snapshot(&cold));
            }
        }
    };
}
base_sync_case!(recorded_revision, true);
base_sync_case!(no_revision, false);

macro_rules! moving_base_case {
    ($name:ident, $key:expr, $value:expr) => {
        mod $name {
            use super::*;
            #[test]
            fn zit_catch_up_treats_an_empty_claim_or_fold_mark_as_a_moved_base() {
                let f = Fixture::new(stringify!($name), true);
                let existing = database_path(&f.worktree);
                let layer = LayeredStore::create(&existing, f.base_reader()).unwrap();
                let vcs = GitVcs::default();
                let (handle, _) = build_overlay(layer, f.base.content_revision().unwrap(), &vcs, &f.worktree,
                    &Revision(f.commit.clone()), &options(&vcs), &mut |_| {}, None).unwrap();
                drop(handle);
                let before = std::fs::read(&existing).unwrap();
                f.base.set_metadata($key, $value, 1_000).unwrap();
                let result = catch_up_overlay(&existing, f.base_reader(), &vcs, &f.worktree, false, &options(&vcs), &mut |_| {}, None);
                assert!(matches!(result, Err(OverlayError::BaseMoving)));
                assert_eq!(std::fs::read(&existing).unwrap(), before);
                assert_eq!(read_layer_currency(&f.state, &f.worktree).unwrap(), Some(OverlayCurrency::Stale));
                let missing = f._tree.root.join("missing.db");
                let result = catch_up_overlay(&missing, f.base_reader(), &vcs, &f.worktree, false, &options(&vcs), &mut |_| {}, None);
                assert!(matches!(result, Err(OverlayError::BaseMoving)));
                assert!(!missing.exists());
            }
        }
    };
}
moving_base_case!(empty_claim, INDEXED_AT_COMMIT_KEY, "");
moving_base_case!(fold_mark, FOLD_IN_KEY, "in-progress");

macro_rules! cancelled_catch_up_case {
    ($name:ident, $kind:expr) => {
        mod $name {
            use super::*;

            #[test]
            fn zit_catch_up_overlay_cancel_keeps_marks_until_completed() {
                let f = Fixture::new(stringify!($name), true);
                f.change_worktree();
                let path = database_path(&f.worktree);
                let vcs = GitVcs::default();
                match $kind {
                    "missing" => assert!(!path.exists()),
                    "marked" => f.interrupted(),
                    _ => {
                        let layer = LayeredStore::create(&path, f.base_reader()).unwrap();
                        let (handle, result) = build_overlay(layer, f.base.content_revision().unwrap(), &vcs,
                            &f.worktree, &Revision(f.commit.clone()), &options(&vcs), &mut |_| {}, None).unwrap();
                        assert!(result.success);
                        match $kind {
                            "stale" => handle.set_metadata(INDEXED_AT_COMMIT_KEY, "", 1_000).unwrap(),
                            "scope" => handle.set_metadata(LAYER_SCOPE_DIGEST_KEY, "", 1_000).unwrap(),
                            _ => {}
                        }
                    }
                }
                if $kind != "missing" {
                    let layer = LayeredStore::open_reader(&path, f.base_reader()).unwrap();
                    let expected = match $kind {
                        "stale" => OverlayCurrency::Stale,
                        "marked" => OverlayCurrency::Marked,
                        _ => OverlayCurrency::Current,
                    };
                    assert_eq!(::index::overlay::overlay_currency_of(&layer).unwrap(), expected);
                    if $kind == "scope" {
                        assert_eq!(layer.own_metadata(LAYER_SCOPE_DIGEST_KEY).unwrap().as_deref(), Some(""));
                    }
                    if $kind == "refresh" {
                        assert!(!layer.own_metadata(LAYER_SCOPE_DIGEST_KEY).unwrap().unwrap_or_default().is_empty());
                    }
                }
                let cancel = AtomicBool::new(false);
                let mut progress = |p: &IndexProgress| {
                    if matches!(p.phase, IndexPhase::Storing) && p.current == 1 {
                        cancel.store(true, Ordering::SeqCst);
                    }
                };
                let (handle, result) = catch_up_overlay(&path, f.base_reader(), &vcs, &f.worktree,
                    $kind == "refresh", &options(&vcs), &mut progress, Some(&cancel)).unwrap();
                if $kind == "refresh" {
                    assert!(result.is_none());
                    assert!(!cancel.load(Ordering::SeqCst));
                    assert_eq!(handle.own_completion().unwrap(), ::store::IndexCompletion::Complete);
                    assert!(handle.metadata(OVERLAY_BUILD_KEY).unwrap().unwrap_or_default().is_empty());
                    return;
                }
                assert!(result.unwrap().cancelled);
                assert!(cancel.load(Ordering::SeqCst));
                assert_eq!(handle.own_completion().unwrap(), ::store::IndexCompletion::Incomplete);
                assert_eq!(handle.metadata(OVERLAY_BUILD_KEY).unwrap().as_deref(), Some("1"));
                drop(handle);
                let (handle, result) = catch_up_overlay(&path, f.base_reader(), &vcs, &f.worktree,
                    false, &options(&vcs), &mut |_| {}, None).unwrap();
                assert!(result.unwrap().success);
                assert_eq!(handle.own_completion().unwrap(), ::store::IndexCompletion::Complete);
                assert!(handle.metadata(OVERLAY_BUILD_KEY).unwrap().unwrap_or_default().is_empty());
            }
        }
    };
}
cancelled_catch_up_case!(cancel_stale, "stale");
cancelled_catch_up_case!(cancel_refresh, "refresh");
cancelled_catch_up_case!(cancel_scope, "scope");
cancelled_catch_up_case!(cancel_missing, "missing");
cancelled_catch_up_case!(cancel_marked, "marked");

#[test]
fn zit_sync_paths_cancel_keeps_own_mark_until_full_walk() {
    let f = Fixture::new("sync-paths-cancel-own-mark", true);
    let vcs = GitVcs::default();
    let path = database_path(&f.worktree);
    let layer = LayeredStore::create(&path, f.base_reader()).unwrap();
    let (handle, result) = build_overlay(layer, f.base.content_revision().unwrap(), &vcs, &f.worktree,
        &Revision(f.commit.clone()), &options(&vcs), &mut |_| {}, None).unwrap();
    assert!(result.success);
    drop(handle);
    write(&f.worktree, "edit.rs", "pub fn edit_again() {}\n");
    write(&f.worktree, "dirty.rs", "pub fn dirty_again() {}\n");
    let changes = ::watcher::ChangeSet { changed: vec!["edit.rs".into(), "dirty.rs".into()], ..Default::default() };
    let handle = LayeredStore::open(&path, f.base_reader()).unwrap().into_store();
    let cancel = AtomicBool::new(false);
    let mut progress = |p: &IndexProgress| {
        if matches!(p.phase, IndexPhase::Storing) && p.current == 1 {
            cancel.store(true, Ordering::SeqCst);
        }
    };
    let result = ::index::sync_paths(&f.worktree, &handle, &changes, &options(&vcs),
        None, &mut NoSearchSink, &mut progress, Some(&cancel)).unwrap();
    assert!(result.cancelled);
    assert!(!result.success);
    assert!(cancel.load(Ordering::SeqCst));
    assert_eq!(handle.own_completion().unwrap(), ::store::IndexCompletion::Incomplete);
    let result = ::index::sync_paths(&f.worktree, &handle, &Default::default(), &options(&vcs),
        None, &mut NoSearchSink, &mut |_| {}, None).unwrap();
    assert!(result.success);
    assert_eq!(result.files_checked, 4);
    assert_eq!(handle.own_completion().unwrap(), ::store::IndexCompletion::Complete);
}

fn graph_rows(store: &Store) -> (Vec<String>, Vec<String>, Vec<String>) {
    let kinds: Vec<_> = EdgeKind::ALL.iter().map(|kind| ReferenceKind::Edge(*kind))
        .chain([ReferenceKind::FunctionRef]).collect();
    let (mut nodes, mut edges, mut references) = (Vec::new(), Vec::new(), Vec::new());
    for file in store.all_files().unwrap() {
        let file_nodes = store.nodes_by_file(&file.path).unwrap();
        let ids: Vec<_> = file_nodes.iter().map(|node| node.id.as_str()).collect();
        edges.extend(store.edges_out_of(&ids, &[]).unwrap().iter().map(|edge| format!("{edge:?}")));
        for id in ids {
            references.extend(store.references_from(id, &kinds).unwrap().into_iter()
                .map(|r| format!("{:?}", UnresolvedReference { row_id: None, ..r })));
        }
        nodes.extend(file_nodes.iter().map(|node| format!("{node:?}")));
    }
    nodes.sort();
    edges.sort();
    references.sort();
    (nodes, edges, references)
}

fn reference_sites(rows: &[(UnresolvedReference, ::shared::Node)]) -> Vec<(String, String, u32, u32)> {
    rows.iter().map(|(reference, node)|
        (node.file_path.clone(), reference.reference_name.clone(), reference.line, reference.column)).collect()
}

#[test]
fn zit_overlay_unresolved_references_match_a_fresh_index() {
    let f = Fixture::with_base_files("wire-unresolved", true, true, true, &[("m1.rs", "pub fn m1() {}\n")]);
    write(&f.worktree, "m1.rs", "pub fn m1() { f2(); }\n");
    write(&f.worktree, "added.rs", "pub fn added_caller() { g7(); }\n");
    git(&f.worktree, &["add", "-A"]);
    git(&f.worktree, &["commit", "-q", "-m", "unresolved calls"]);
    let vcs = GitVcs::default();
    let opts = IndexOptions { resolve: true, ..options(&vcs) };
    let (layer, result) = catch_up_overlay(&database_path(&f.worktree), f.base_reader(), &vcs, &f.worktree,
        false, &opts, &mut |_| {}, None).unwrap();
    assert!(result.unwrap().success);
    let full = Store::open_writer(&f._tree.root.join("full.db")).unwrap();
    assert!(index_repo(&f.worktree, &full, &opts, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);

    let mut layer_rows = Vec::new();
    for (name, path) in [("f2", "m1.rs"), ("g7", "added.rs")] {
        let named = layer.failed_references_named(&[name]).unwrap();
        let full_name = layer.failed_references_with_full_name(&[name]).unwrap();
        let fresh_named = full.failed_references_named(&[name]).unwrap();
        let fresh_full_name = full.failed_references_with_full_name(&[name]).unwrap();
        for (read, rows) in [("layer named", &named), ("layer full-name", &full_name),
            ("fresh named", &fresh_named), ("fresh full-name", &fresh_full_name)] {
            assert_eq!(rows.len(), 1, "{name}: {read} site count");
            assert_eq!(rows[0].1.file_path, path, "{name}: {read} file");
            assert_eq!(rows[0].0.reference_name, name, "{name}: {read} reference name");
        }
        assert_eq!(reference_sites(&named), reference_sites(&fresh_named), "{name}: named sites");
        assert_eq!(reference_sites(&full_name), reference_sites(&fresh_full_name), "{name}: full-name sites");
        assert_eq!(reference_sites(&named), reference_sites(&full_name), "{name}: layer read sites");
        layer_rows.push((name, named, full_name));
    }
    // `unlinked_reference_sites` counts a site once only if both reads give it the same `row_id`.
    for (name, named, full_name) in layer_rows {
        assert!(named[0].0.row_id.is_some(), "{name}: layer named row id");
        assert_eq!(named[0].0.row_id, full_name[0].0.row_id, "{name}: layer named versus full-name row id");
    }
}

#[test]
fn zit_overlay_plus_base_equals_one_index_synced_with_the_same_changes() {
    let f = Fixture::with_calls("wire-equivalence", true, true, true);
    f.change_worktree();
    write(&f.worktree, "edit.rs", "use crate::keep::keep;\npub fn edited() { keep(); }\n");
    let vcs = GitVcs::default();
    let opts = IndexOptions { resolve: true, ..options(&vcs) };
    let (layer, result) = catch_up_overlay(&database_path(&f.worktree), f.base_reader(), &vcs, &f.worktree,
        false, &opts, &mut |_| {}, None).unwrap();
    assert!(result.unwrap().success);
    let full = Store::open_writer(&f._tree.root.join("full.db")).unwrap();
    assert!(index_repo(&f.worktree, &full, &opts, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
    let edited = full.nodes_by_file("edit.rs").unwrap().into_iter().find(|n| n.name == "edited").unwrap();
    let keep = full.nodes_by_file("keep.rs").unwrap().into_iter().find(|n| n.name == "keep").unwrap();
    assert!(full.edges_out_of(&[&edited.id], &[]).unwrap().iter()
        .any(|edge| edge.kind == EdgeKind::Calls && edge.target == keep.id));
    assert!(full.references_from(&keep.id, &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap().iter()
        .any(|reference| reference.reference_name == "dirty"));
    assert_eq!(files(&layer).iter().map(|f| f.0.as_str()).collect::<Vec<_>>(), ["add.rs", "dirty.rs", "edit.rs", "keep.rs", "src/lib.rs"]);
    assert_eq!(files(&layer), files(&full));
    let (layer_nodes, layer_edges, layer_references) = graph_rows(&layer);
    let (full_nodes, full_edges, full_references) = graph_rows(&full);
    assert_eq!(layer_nodes, full_nodes);
    assert_eq!(layer_edges, full_edges);
    assert_eq!(layer_references, full_references);
    assert_eq!(read_index_build_facts(&layer).unwrap(), read_index_build_facts(&full).unwrap());
}
