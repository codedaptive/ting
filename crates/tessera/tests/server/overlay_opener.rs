// codechi:test rit
//! The machine server opens a registered overlay over its base for callers.

use ::builder::registry::{register_project_over, ProjectKind, RegisterOptions};
use ::host_lock::writer::{release_writer_lock_at_path, try_acquire_writer_lock, WriterAcquire, WRITER_LOCK_FILE};
use ::index::overlay::{build_overlay, overlay_currency_of, OverlayCurrency};
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};
use ::index::{index_repo, IndexOptions, NoSearchSink, INDEXED_AT_COMMIT_KEY};
use ::repo_state::{GitVcs, Revision};
use ::store::{location::{database_path, DEFAULT_INDEX_DIR}, LayeredStore, Store};
use serde_json::Value;

use crate::cli_server::Server;
use crate::fixture::{git, TempDir};
use crate::process_slot::process_slot;

#[test]
fn zit_registered_overlay_answers_callers_with_merged_rows() {
    let _slot = process_slot(false);
    let tree = TempDir::new("registered-overlay-opener");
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
    let overlay = tree.path.join("worktree");
    git(&base_root, &["worktree", "add", "-q", "--detach", overlay.to_str().unwrap(), "HEAD"]);
    std::fs::write(overlay.join("added.ts"),
        "import { target } from './base';\nexport function overlayCaller() { target(); }\n").unwrap();
    git(&overlay, &["add", "added.ts"]);
    git(&overlay, &["commit", "-q", "-m", "overlay"]);
    let state = tree.path.join("state");
    register_project_over(&state, &overlay, &RegisterOptions {
        base: Some(base_root.to_str().unwrap().into()), kind: Some(ProjectKind::Overlay),
        ..RegisterOptions::default()
    }, &vcs).unwrap();
    let layer = LayeredStore::create(&database_path(&overlay),
        Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
    let (layer, built) = build_overlay(layer, base.content_revision().unwrap(), &vcs, &overlay,
        &Revision(commit), &options, &mut |_| {}, None).unwrap();
    assert!(built.success, "{built:?}");
    drop(layer);
    drop(base);

    let server = Server::new(state);
    let output = server.command(&overlay).args(["callers", "target", "-p", overlay.to_str().unwrap(), "--json"])
        .env("CCTING_NO_WATCH", "1").output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
    let callers = answer["callers"].as_array().unwrap();
    for expected in ["baseCaller", "overlayCaller"] {
        assert!(callers.iter().any(|caller| caller["name"] == expected), "missing {expected}: {answer}");
    }
}

pub(super) struct MovedBase {
    _tree: TempDir,
    pub(super) overlay: PathBuf,
    pub(super) state: PathBuf,
}

impl MovedBase {
    pub(super) fn new(name: &str) -> Self {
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

#[test]
fn zit_moved_base_whose_catch_up_cannot_finish_answers_guidance() {
    let _slot = process_slot(false);
    let f = MovedBase::new("overlay-moved-bound");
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

pub(super) fn output_before(command: &mut Command, deadline: Instant) -> Option<Output> {
    let mut child = command.stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    loop {
        if child.try_wait().unwrap().is_some() {
            return Some(child.wait_with_output().unwrap());
        }
        if Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            return None;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn zit_moved_base_answers_then_catches_up() {
    let _slot = process_slot(false);
    let f = MovedBase::new("overlay-moved-caught-up");
    let server = Server::new(f.state.clone());
    let deadline = Instant::now() + Duration::from_secs(20);
    let call = || {
        let mut command = server.command(&f.overlay);
        command.args(["callers", "target", "-p", f.overlay.to_str().unwrap(), "--json"])
            .env("CCTING_NO_WATCH", "1")
            .env("CCTING_FRESH_TIMEOUT_MS", "0");
        let output = output_before(&mut command, deadline).expect("overlay call exceeded deadline");
        assert_eq!(output.status.code(), Some(0), "{}", String::from_utf8_lossy(&output.stderr));
        serde_json::from_slice::<Value>(&output.stdout).unwrap()
    };
    loop {
        let answer = call();
        let incomplete = answer["completeness"]["reasons"].as_array()
            .is_some_and(|reasons| reasons.iter().any(|reason| reason["kind"] == "incomplete-index"));
        if !incomplete && answer["callers"].as_array().is_some_and(|rows| {
            rows.iter().any(|row| row["name"] == "movedBaseCaller")
        }) {
            break;
        }
        assert!(incomplete || answer["message"].as_str().is_some_and(|m| {
            m.contains("is being brought up to date over its base's new revision")
        }), "{answer}");
        assert!(Instant::now() < deadline, "catch-up exceeded deadline: {answer}");
    }
    let layer = LayeredStore::open_reader(&database_path(&f.overlay),
        Box::new(Store::open_reader(&database_path(&f._tree.path.join("base"))).unwrap())).unwrap();
    assert_eq!(overlay_currency_of(&layer).unwrap(), OverlayCurrency::Current);
}

#[test]
fn zit_releasing_the_base_file_closes_both_folders() {
    use ::server_core::projects::{open_status_project, OpenProjects, ProjectHandle};
    use std::path::Path;
    use std::sync::Arc;

    let tree = TempDir::new("release-base-file");
    let base_root = tree.path.join("base");
    std::fs::create_dir_all(&base_root).unwrap();
    std::fs::write(base_root.join("base.ts"), "export function target() {}\n").unwrap();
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
    let revision = base.content_revision().unwrap();
    let overlays = [tree.path.join("one"), tree.path.join("two")];
    for overlay in &overlays {
        git(&base_root, &["worktree", "add", "-q", "--detach", overlay.to_str().unwrap(), "HEAD"]);
        std::fs::write(overlay.join("added.ts"), "export function overlayOnly() {}\n").unwrap();
        git(overlay, &["add", "added.ts"]);
        git(overlay, &["commit", "-q", "-m", "overlay"]);
        let layer = LayeredStore::create(&database_path(overlay),
            Box::new(Store::open_reader(base.path()).unwrap())).unwrap();
        let (layer, built) = build_overlay(layer, revision, &vcs, overlay,
            &Revision(commit.clone()), &options, &mut |_| {}, None).unwrap();
        assert!(built.success, "{built:?}");
        drop(layer);
    }
    drop(base);

    let bases_of: Arc<dyn Fn(&Path) -> Vec<PathBuf> + Send + Sync> = {
        let base_root = base_root.clone();
        Arc::new(move |_| vec![base_root.clone()])
    };
    let table = OpenProjects::new({
        let bases_of = bases_of.clone();
        Arc::new(move |root| ::tool_support::project::open_indexed_project_over(root, &bases_of(root)))
    }, None).with_project_stack({
        let bases_of = bases_of.clone();
        Arc::new(move |root, key| ::server_host::overlay::layer_stack_files(root, &bases_of(root), key))
    }).with_status_opener({
        let bases_of = bases_of.clone();
        Arc::new(move |root, folder| {
            open_status_project(root, &bases_of(root), folder, None)
                .map(|p| -> Arc<dyn ProjectHandle> { Arc::new(p) })
        })
    });
    let mut handles = Vec::new();
    for overlay in &overlays {
        let project = table.open(overlay).unwrap();
        let status = table.open_status_in(overlay, None).unwrap().unwrap();
        handles.push(Arc::downgrade(&project));
        handles.push(Arc::downgrade(&status));
    }
    assert!(handles.iter().all(|handle| handle.upgrade().is_some()));
    table.release_holding_fenced(&database_path(&base_root), || {
        assert!(handles.iter().all(|handle| handle.upgrade().is_none()));
    });
    for overlay in &overlays {
        assert!(table.open(overlay).is_ok());
        assert!(table.open_status_in(overlay, None).unwrap().is_some());
    }
}
