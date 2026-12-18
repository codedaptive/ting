// codechi:test rit
//! Registration through a real builder holding a seeded worktree.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ::builder::registry::{layer_path, project_layer_of, register_project, registered_project_of, ProjectKind, RegisterOptions, PROJECT_FLAG_SEEDED};
use ::builder::seed::{read_seed_nonce, seed_from_sibling, SEED_NONCE_KEY};
use ::builder::{BuilderQueue, EnsureOutcome, SystemClock};
use ::builder_process::BuilderClient;
use ::host_lock::writer::{read_writer_lock, REBUILD_LOCK_FILE, WRITER_LOCK_FILE};
use ::store::location::database_path;
use ::store::{LayeredStore, Store};
use ::watch_sync::WatchSyncError;

use crate::builder_process_support::{builder_log, client_options, force_kill, job_ended_ok, queue_lease_free, wait_until, writer_pid, BUILDER_NO_WATCH, LIMIT};
use crate::support::{git, snapshot, temp_tree, write, TempTree};
use crate::test_client::TestClient;

struct Fixture {
    tree: TempTree,
    state: PathBuf,
    base: PathBuf,
    root: PathBuf,
    nonce: String,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let tree = temp_tree(name);
        let base = tree.root.join("base");
        write(&base, "a.rs", "pub fn base_marker() {}\n");
        git(&base, &["init", "-q"]);
        git(&base, &["add", "."]);
        git(&base, &["commit", "-q", "-m", "base"]);
        git(&base, &["worktree", "add", "-q", "--detach", "../root", "HEAD"]);
        let root = std::fs::canonicalize(tree.root.join("root")).unwrap();
        let base = std::fs::canonicalize(base).unwrap();
        let vcs = ::repo_state::GitVcs::default();
        let store = Store::open_writer(&database_path(&base)).unwrap();
        let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
        assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
        let nonce = seed_from_sibling(&root, &base, None, None).unwrap().nonce;
        let state = tree.root.join("state");
        register_project(&state, &root, &RegisterOptions {
            seeded: true, seed_nonce: Some(nonce.clone()), ..Default::default()
        }).unwrap();
        assert_ne!(registered_project_of(&state, &root).unwrap().flags & PROJECT_FLAG_SEEDED, 0);
        assert_eq!(read_seed_nonce(&root, None).as_deref(), Some(nonce.as_str()));
        Self { tree, state, base, root, nonce }
    }

    fn client(&self, gate: Option<&Path>) -> TestClient {
        let mut options = client_options(&self.state, Duration::from_secs(20));
        options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
        if let Some(gate) = gate {
            options.envs.push(("CCTING_BUILDER_PROCESS_TEST_COLD_BUILD_GATE".into(), gate.into()));
        }
        TestClient::start(options)
    }

    fn root(&self) -> &str { self.root.to_str().unwrap() }
    fn base(&self) -> &str { self.base.to_str().unwrap() }

    fn overlay(&self) -> Store {
        let base = Store::open_reader(&database_path(&self.base)).unwrap();
        LayeredStore::open_reader(&database_path(&self.root), Box::new(base)).unwrap().into_store()
    }
}

// The request and caught_up have no reply timeout. Kill the builder if either stops answering.
fn hang_guard(pid: u32) -> Sender<()> {
    let (cancel, cancelled) = mpsc::channel();
    std::thread::spawn(move || {
        if let Err(RecvTimeoutError::Timeout) = cancelled.recv_timeout(Duration::from_secs(600)) {
            force_kill(pid);
        }
    });
    cancel
}

fn held(client: &BuilderClient, f: &Fixture) -> Sender<()> {
    assert_eq!(client.ensure(f.root(), None), EnsureOutcome::Ready { root: f.root().into() });
    let pid = client.pid().unwrap();
    let guard = hang_guard(pid);
    client.caught_up(f.root());
    assert_eq!(writer_pid(&f.root), Some(pid));
    guard
}

fn hold_large_build(client: &BuilderClient, f: &Fixture) -> String {
    let root = f.tree.root.join("large");
    for n in 0..1_001 {
        write(&root, &format!("src/m{n}.rs"), &format!("pub fn large_marker_{n}() {{}}\n"));
    }
    git(&root, &["init", "-q"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "large"]);
    let root = std::fs::canonicalize(root).unwrap().to_string_lossy().into_owned();
    assert_eq!(client.ensure(&root, None), EnsureOutcome::Building { root: root.clone() });
    assert!(wait_until(|| builder_log(&f.state).iter().any(|line|
        line.ends_with(&format!(" job start cold-build {root}")))), "{:?}", builder_log(&f.state));
    root
}

fn ready(client: &BuilderClient, root: &str) {
    let deadline = Instant::now() + LIMIT;
    loop {
        match client.ensure(root, None) {
            EnsureOutcome::Ready { root: answer } => { assert_eq!(answer, root); return; }
            EnsureOutcome::Building { root: answer } => assert_eq!(answer, root),
            other => panic!("unexpected ensure: {other:?}"),
        }
        assert!(Instant::now() < deadline, "builder never became ready");
    }
}

#[test]
fn zit_register_over_a_held_seeded_root_drops_its_index_and_builds_the_overlay() {
    let f = Fixture::new("register-request-overlay");
    write(&f.root, "a.rs", "pub fn worktree_marker() {}\n");
    let guard = f.client(None);
    let client = guard.client.as_ref().unwrap();
    let _hang = held(client, &f);
    let record = client.register(f.root(), f.base(), ProjectKind::Overlay).unwrap();
    assert_eq!(record.root, f.root());
    assert_eq!(record, registered_project_of(&f.state, &f.root).unwrap());
    let layer = project_layer_of(&f.state, &f.root).unwrap();
    assert_eq!((layer.root.as_str(), layer.kind, layer.base.as_str()), (f.root(), ProjectKind::Overlay, f.base()));
    assert_eq!(writer_pid(&f.root), client.pid());
    let overlay = f.overlay();
    assert!(!overlay.nodes_by_name("worktree_marker").unwrap().is_empty());
    // Through the overlay's merged view: the dropped index's seed nonce is gone. read_seed_nonce cannot show it, since
    // its plain reader refuses an overlay (OverlayNeedsBase) and it answers None.
    assert_ne!(overlay.metadata(SEED_NONCE_KEY).unwrap().as_deref(), Some(f.nonce.as_str()));
    assert_eq!(client.ensure(f.root(), None), EnsureOutcome::Ready { root: f.root().into() });
}

#[test]
fn zit_overlay_register_open_and_catch_up_end_while_a_large_cold_build_is_held() {
    let f = Fixture::new("register-while-large-held");
    write(&f.root, "a.rs", "pub fn worktree_marker() {}\n");
    let gate = f.tree.root.join("release-cold-build");
    let guard = f.client(Some(&gate));
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    let large = hold_large_build(client, &f);
    let _held = held(client, &f);
    let before = builder_log(&f.state).len();
    client.register(f.root(), f.base(), ProjectKind::Overlay).unwrap();
    client.caught_up(f.root());
    assert!(wait_until(|| job_ended_ok(&f.state, "open", f.root())
        && job_ended_ok(&f.state, "catch-up", f.root())));
    let lines = builder_log(&f.state);
    assert!(lines[before..].iter().any(|line| line.ends_with(&format!(" job end open {} ok", f.root()))), "{lines:?}");
    assert!(lines[before..].iter().any(|line| line.ends_with(&format!(" job end catch-up {} ok", f.root()))), "{lines:?}");
    assert!(!lines.iter().any(|line| line.contains(&format!(" job end cold-build {large}"))), "{lines:?}");
    assert!(!f.overlay().nodes_by_name("worktree_marker").unwrap().is_empty());
    std::fs::write(&gate, "").unwrap();
    assert!(wait_until(|| job_ended_ok(&f.state, "cold-build", &large)), "{:?}", builder_log(&f.state));
}

#[test]
fn zit_register_reports_its_overlay_open_failure() {
    let f = Fixture::new("register-open-failure");
    let guard = f.client(None);
    let client = guard.client.as_ref().unwrap();
    let _hang = held(client, &f);
    let base = Store::open_writer(&database_path(&f.base)).unwrap();
    base.begin_index_job(1).unwrap();
    base.close().unwrap();
    let result = client.register(f.root(), f.base(), ProjectKind::Overlay);
    assert!(matches!(&result, Err(WatchSyncError::Failed(_))), "{result:?}");
    let Err(WatchSyncError::Failed(message)) = result else { unreachable!() };
    let prefix = format!("{} is registered as an overlay over {}, but its open failed: ", f.root(), f.base());
    let detail = message.strip_prefix(&prefix).unwrap_or_else(|| panic!("{message}"));
    assert!(!detail.is_empty());
    assert!(detail.contains(&format!("the base of {} is being written; its overlay is not current yet", f.root())), "{detail}");
    let layer = project_layer_of(&f.state, &f.root).unwrap();
    assert_eq!((layer.root.as_str(), layer.kind, layer.base.as_str()), (f.root(), ProjectKind::Overlay, f.base()));
}

macro_rules! refusal_case {
    ($name:ident, $scenario:literal) => {
        mod $name {
            use super::*;
            #[test]
            fn zit_a_refused_register_comes_back_with_the_registry_reason() {
                let f = Fixture::new(concat!("register-refusal-", $scenario));
                let guard = f.client(None);
                let client = guard.client.as_ref().unwrap();
                let _hang = held(client, &f);
                let missing = f.tree.root.join("missing");
                let other = f.tree.root.join("other");
                let (base, kind, expected) = if $scenario == "missing" {
                    (missing.to_str().unwrap(), ProjectKind::Overlay, "does not exist".to_owned())
                } else {
                    client.register(f.root(), f.base(), ProjectKind::Overlay).unwrap();
                    if $scenario == "base" {
                        git(&f.base, &["worktree", "add", "-q", "--detach", other.to_str().unwrap(), "HEAD"]);
                    }
                    (if $scenario == "base" { other.to_str().unwrap() } else { f.base() },
                     if $scenario == "kind" { ProjectKind::Index } else { ProjectKind::Overlay },
                     format!("{} is registered as an overlay over {}", f.root(), f.base()))
                };
                let layer_file = layer_path(&f.state, f.root());
                let layer_before = std::fs::read(&layer_file).ok();
                let before = if layer_before.is_some() { snapshot(&f.overlay()) }
                    else { snapshot(&Store::open_reader(&database_path(&f.root)).unwrap()) };
                let nonce_before = read_seed_nonce(&f.root, None);
                let err = client.register(f.root(), base, kind).unwrap_err();
                match err {
                    WatchSyncError::Failed(message) => assert!(message.contains(&expected), "{message}"),
                    other => panic!("expected registry refusal, got {other:?}"),
                }
                assert_eq!(std::fs::read(layer_file).ok(), layer_before);
                let after = if layer_before.is_some() { snapshot(&f.overlay()) }
                    else { snapshot(&Store::open_reader(&database_path(&f.root)).unwrap()) };
                assert_eq!(after, before);
                assert_eq!(read_seed_nonce(&f.root, None), nonce_before);
            }
        }
    };
}
refusal_case!(missing_base, "missing");
refusal_case!(another_kind, "kind");
refusal_case!(another_base, "base");

#[test]
fn zit_an_index_layer_over_a_seeded_copy_cold_builds_and_answers() {
    let f = Fixture::new("register-request-index");
    write(&f.root, "a.rs", "pub fn cold_build_marker() {}\n");
    let gate = f.tree.root.join("release-cold-build");
    let guard = f.client(Some(&gate));
    let client = guard.client.as_ref().unwrap();
    let _hang = held(client, &f);
    let record = client.register(f.root(), f.base(), ProjectKind::Index).unwrap();
    assert_eq!(record.root, f.root());
    let layer = project_layer_of(&f.state, &f.root).unwrap();
    assert_eq!((layer.root.as_str(), layer.kind, layer.base.as_str()), (f.root(), ProjectKind::Index, f.base()));
    assert_eq!(client.ensure(f.root(), None), EnsureOutcome::Building { root: f.root().into() });
    std::fs::write(&gate, "").unwrap();
    ready(client, f.root());
    client.caught_up(f.root());
    assert!(wait_until(|| job_ended_ok(&f.state, "cold-build", f.root())), "{:?}", builder_log(&f.state));
    assert_ne!(read_seed_nonce(&f.root, None).as_deref(), Some(f.nonce.as_str()));
    let index = Store::open_reader(&database_path(&f.root)).unwrap();
    assert!(!index.nodes_by_name("cold_build_marker").unwrap().is_empty());
}

macro_rules! nested_index_layer_case {
    ($name:ident, $auto_seed:expr, $kind:ident, $under_overlay:expr) => {
        mod $name {
            use super::*;

            #[test]
            fn never_holds_the_base() {
                let tree = temp_tree(stringify!($name));
                let base = tree.root.join("base");
                write(&base, "a.rs", "pub fn base_marker() {}\n");
                git(&base, &["init", "-q"]);
                git(&base, &["add", "."]);
                git(&base, &["commit", "-q", "-m", "base"]);
                let base = std::fs::canonicalize(base).unwrap();
                let vcs = ::repo_state::GitVcs::default();
                let store = Store::open_writer(&database_path(&base)).unwrap();
                let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
                assert!(::index::index_repo(&base, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
                store.close().unwrap();
                let state = tree.root.join("state");
                let parent = if $under_overlay {
                    let overlay = tree.root.join("overlay");
                    git(&base, &["worktree", "add", "-q", "--detach", overlay.to_str().unwrap(), "HEAD"]);
                    let overlay = std::fs::canonicalize(overlay).unwrap();
                    register_project(&state, &overlay, &RegisterOptions {
                        base: Some(base.to_str().unwrap().into()),
                        kind: Some(ProjectKind::Overlay),
                        ..Default::default()
                    }).unwrap();
                    assert!(!database_path(&overlay).exists());
                    overlay
                } else {
                    base.clone()
                };
                let root = parent.join(".worktrees/layer");
                git(&base, &["worktree", "add", "-q", "--detach", root.to_str().unwrap(), "HEAD"]);
                let root = std::fs::canonicalize(root).unwrap();
                let root_str = root.to_str().unwrap();
                register_project(&state, &root, &RegisterOptions {
                    base: Some(base.to_str().unwrap().into()),
                    kind: Some(ProjectKind::$kind),
                    ..Default::default()
                }).unwrap();
                let layer = project_layer_of(&state, &root).unwrap();
                assert_eq!((layer.root.as_str(), layer.kind, layer.base.as_str()),
                    (root_str, ProjectKind::$kind, base.to_str().unwrap()));
                assert!(!database_path(&root).exists());

                let gate = tree.root.join("release-cold-build");
                let mut options = client_options(&state, Duration::from_secs(20));
                options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
                options.envs.push(("CCTING_BUILDER_PROCESS_TEST_COLD_BUILD_GATE".into(), gate.clone().into()));
                if !$auto_seed {
                    options.envs.push(("CCTING_NO_AUTO_SEED".into(), "1".into()));
                }
                let guard = TestClient::start(options);
                let client = guard.client.as_ref().unwrap();
                let _hang = hang_guard(client.pid().unwrap());
                let expected = if ProjectKind::$kind == ProjectKind::Overlay {
                    // With seeding off, even a first overlay build is not automatic; without a database it answers none.
                    EnsureOutcome::NoIndex { worktree: None, unbuilt: None }
                } else if $auto_seed {
                    EnsureOutcome::Building { root: root_str.into() }
                } else {
                    EnsureOutcome::NoIndex { worktree: None, unbuilt: None }
                };
                assert_eq!(client.ensure(root_str, None), expected);
                if $auto_seed {
                    std::fs::write(&gate, "").unwrap();
                    ready(client, root_str);
                    client.caught_up(root_str);
                    assert!(wait_until(|| job_ended_ok(&state, "cold-build", root_str)), "{:?}", builder_log(&state));
                    assert!(database_path(&root).exists());
                }
                assert!(!builder_log(&state).iter().any(|line|
                    line.contains(&format!(" job start seed {root_str}"))));
                if ProjectKind::$kind == ProjectKind::Overlay {
                    assert!(!builder_log(&state).iter().any(|line|
                        line.contains(&format!(" job start open {root_str}"))
                            || line.contains(&format!(" job start cold-build {root_str}"))));
                }
            }
        }
    };
}
nested_index_layer_case!(zit_an_index_layer_nested_seed_off, false, Index, false);
nested_index_layer_case!(zit_an_index_layer_nested_seed_on, true, Index, false);
nested_index_layer_case!(zit_an_index_layer_nested_under_overlay_seed_on, true, Index, true);
nested_index_layer_case!(zit_an_overlay_layer_nested_seed_off, false, Overlay, false);

#[test]
fn zit_index_registration_with_auto_seed_disabled_leaves_no_build_or_locks() {
    let f = Fixture::new("register-request-index-no-seed");
    let mut options = client_options(&f.state, Duration::from_secs(20));
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    options.envs.push(("CCTING_NO_AUTO_SEED".into(), "1".into()));
    let guard = TestClient::start(options);
    let client = guard.client.as_ref().unwrap();
    let _hang = held(client, &f);
    let before = builder_log(&f.state).len();

    let record = client.register(f.root(), f.base(), ProjectKind::Index).unwrap();
    assert_eq!(record.root, f.root());
    assert_eq!(read_writer_lock(&f.root, REBUILD_LOCK_FILE), None);
    assert_eq!(read_writer_lock(&f.root, WRITER_LOCK_FILE), None);
    assert_eq!(client.ensure(f.root(), None), EnsureOutcome::NoIndex { worktree: None, unbuilt: None });
    assert!(!builder_log(&f.state)[before..].iter().any(|line|
        line.contains(&format!(" job start cold-build {}", f.root()))
            || line.contains(&format!(" job start open {}", f.root()))));

    client.stop();
    assert!(wait_until(|| queue_lease_free(&f.state)), "{:?}", builder_log(&f.state));
    let queue = BuilderQueue::open(&f.state, Arc::new(SystemClock)).unwrap().state();
    assert!(queue.waiting.iter().chain(queue.running.iter()).all(|job| job.root != f.root()));
}
