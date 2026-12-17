//! The machine server opens a registered overlay over its base for callers.

mod merged;
pub(crate) use merged::*;

use ::builder_registry::{register_project_over, RegisterOptions};
use index_data::ProjectKind;
use ::host_lock_writer::{release_writer_lock_at_path, try_acquire_writer_lock, WriterAcquire, WRITER_LOCK_FILE};
use ::index_overlay::{build_overlay, overlay_currency_of, OverlayCurrency};
use std::path::PathBuf;
use ::index_build::index_repo;
use ::index_types::IndexOptions;
use ::index_search::NoSearchSink;
use ::graph_data::status::INDEXED_AT_COMMIT_KEY;
use ccvcslib::{GitVcs, Revision};
use graph_data::DEFAULT_INDEX_DIR;
use ::store_location::database_path;
use ::store_overlay::LayeredStore;
use ::store_handle::Store;
use serde_json::Value;

use crate::cli_server::Server;
use crate::fixture::{git, TempDir};
use crate::process_slot::process_slot;

struct MovedBase {
    _tree: TempDir,
    overlay: PathBuf,
    state: PathBuf,
}

impl MovedBase {
    fn new(name: &str) -> Self {
        let tree = TempDir::new(name);
        let base_root = tree.path.join("base");
        std::fs::create_dir_all(&base_root).unwrap();
        std::fs::write(base_root.join("base.ts"),
            "export function target() {}\nexport function baseCaller() { target(); }\n").unwrap();
        git(&base_root, &["init", "-q"]);
        std::fs::write(base_root.join(".git/info/exclude"), format!("{DEFAULT_INDEX_DIR}/\n")).unwrap();
        git(&base_root, &["add", "."]);
        git(&base_root, &["commit", "-q", "-m", "base"]);
        let vcs = GitVcs::default();
        let options = IndexOptions { indexed_at: Some(1_000), threads: 1, files_per_batch: 1,
            git: Some(&vcs), ..IndexOptions::default() };
        let base = Store::open_writer(&database_path(&base_root)).unwrap();
        assert!(index_repo(&base_root, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        let commit = base.metadata(INDEXED_AT_COMMIT_KEY).unwrap().unwrap();
        let old_revision = base.content_revision().unwrap();
        let overlay = tree.path.join("worktree");
        git(&base_root, &["worktree", "add", "-q", "--detach", overlay.to_str().unwrap(), "HEAD"]);
        std::fs::write(overlay.join("added.ts"), "export function overlayOnly() {}\n").unwrap();
        git(&overlay, &["add", "added.ts"]);
        git(&overlay, &["commit", "-q", "-m", "overlay"]);
        let state = tree.path.join("state");
        register_project_over(&state, &overlay, &RegisterOptions {
            base: Some(base_root.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay),
            ..RegisterOptions::default()
        }, &vcs).unwrap();
        let layer = LayeredStore::create(&database_path(&overlay),
            Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
        let (layer, built) = build_overlay(layer, old_revision, &vcs, &overlay,
            &Revision(commit), &options, &mut |_| {}, None).unwrap();
        assert!(built.success, "{built:?}");
        drop(layer);

        std::fs::write(base_root.join("base.ts"),
            "export function target() {}\nexport function baseCaller() { target(); }\nexport function movedBaseCaller() { target(); }\n").unwrap();
        git(&base_root, &["add", "base.ts"]);
        git(&base_root, &["commit", "-q", "-m", "move base"]);
        git(&base_root, &["branch", "moved-base"]);
        git(&overlay, &["cherry-pick", "--no-edit", "moved-base"]);
        assert!(index_repo(&base_root, &base, &options, &mut NoSearchSink, &mut |_| {}, None).unwrap().success);
        assert_ne!(base.content_revision().unwrap(), old_revision);
        let layer = LayeredStore::open_reader(&database_path(&overlay),
            Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
        assert_eq!(overlay_currency_of(&layer).unwrap(), OverlayCurrency::Stale);
        drop(layer);
        drop(base);
        Self { _tree: tree, overlay, state }
    }
}

struct WriterLock(PathBuf);

impl Drop for WriterLock {
    fn drop(&mut self) {
        release_writer_lock_at_path(&self.0);
    }
}

pub(crate) fn zit_moved_base_whose_catch_up_cannot_finish_answers_guidance() {
    let _slot = process_slot(false);
    let f = MovedBase::new("overlay-moved-bound");
    // Hold the overlay's writer lock so the builder's own catch-up on opening its hold cannot finish: the layer stays
    // behind its base whatever the bound (the zero bound only means the server's open hook asks for no catch-up of its own).
    let WriterAcquire::Acquired { pid_path, .. } =
        try_acquire_writer_lock(&f.overlay, "test", WRITER_LOCK_FILE).unwrap() else {
            panic!("overlay writer lock was not acquired");
        };
    let _lock = WriterLock(pid_path);
    let server = Server::new(f.state.clone());
    let output = server.command(&f.overlay)
        .args(["callers", "target", "-p", f.overlay.to_str().unwrap(), "--json"])
        .env("CCTING_NO_WATCH", "1")
        .env("CCTING_FRESH_TIMEOUT_MS", "0")
        .output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(answer["message"].as_str().unwrap().contains("is being brought up to date over its base's new revision"), "{answer}");
    assert!(answer["message"].as_str().unwrap().contains(f.overlay.file_name().unwrap().to_str().unwrap()), "{answer}");
    assert_eq!(answer["completeness"]["complete"], false, "{answer}");
    assert_eq!(answer["completeness"]["reasons"][0]["kind"], "not-run", "{answer}");
    let index_state = answer["indexState"].as_array().unwrap();
    assert_eq!(index_state.len(), 2, "{answer}");
    assert!(index_state[0]["folder"].as_str().unwrap().contains(f.overlay.file_name().unwrap().to_str().unwrap()), "{answer}");
    assert!(!output.stdout.windows(b"movedBaseCaller".len()).any(|w| w == b"movedBaseCaller"), "{answer}");
    assert!(!output.stdout.windows(b"baseCaller".len()).any(|w| w == b"baseCaller"), "{answer}");
}

pub(crate) fn zit_moved_base_is_caught_up_before_the_answer() {
    let _slot = process_slot(false);
    let f = MovedBase::new("overlay-moved-caught-up");
    let server = Server::new(f.state.clone());
    let output = server.command(&f.overlay)
        .args(["callers", "target", "-p", f.overlay.to_str().unwrap(), "--json"])
        .env("CCTING_NO_WATCH", "1")
        .env_remove("CCTING_FRESH_TIMEOUT_MS")
        .output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
    let callers = answer["callers"].as_array().unwrap();
    assert!(callers.iter().any(|caller| caller["name"] == "movedBaseCaller"), "{answer}");
    assert!(!String::from_utf8_lossy(&output.stdout).contains("is being brought up to date"), "{answer}");
    let layer = LayeredStore::open_reader(&database_path(&f.overlay),
        Box::new(Store::open_reader(&database_path(&f._tree.path.join("base"))).unwrap())).unwrap();
    assert_eq!(overlay_currency_of(&layer).unwrap(), OverlayCurrency::Current);
}
