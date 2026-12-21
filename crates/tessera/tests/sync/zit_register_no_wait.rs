// codechi:test zit

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::Duration;

use ::builder::registry::{project_layer_of, register_project, registered_project_of, ProjectKind, RegisterOptions};
use ::builder::seed::seed_from_sibling;
use ::builder::{BuilderRequest, BuilderService, EnsureOutcome, LayerState, QueuePlace};
use ::builder_process::BuilderClient;
use ::store::location::database_path;
use ::store::{LayeredStore, Store};
use ::watch_sync::WatchSyncError;

use crate::builder_process_support::{builder_log, client_options, force_kill, job_ended_ok, wait_until, writer_pid, BUILDER_NO_WATCH, LIMIT};
use crate::builder_service_support::{options, JobLines};
use crate::support::{git, temp_tree, write, TempTree};
use crate::test_client::TestClient;

struct Fixture {
    tree: TempTree,
    state: PathBuf,
    base: PathBuf,
    root: PathBuf,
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
            seeded: true, seed_nonce: Some(nonce), ..Default::default()
        }).unwrap();
        Self { tree, state, base, root }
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

fn hang_guard(pid: u32) -> Sender<()> {
    let (cancel, cancelled) = mpsc::channel();
    std::thread::spawn(move || {
        if let Err(RecvTimeoutError::Timeout) = cancelled.recv_timeout(Duration::from_secs(600)) {
            force_kill(pid);
        }
    });
    cancel
}

fn held(client: &BuilderClient, f: &Fixture) {
    assert_eq!(client.ensure(f.root(), None), EnsureOutcome::Ready { root: f.root().into() });
    client.caught_up(f.root());
    assert_eq!(writer_pid(&f.root), client.pid());
}

#[test]
fn zit_register_and_catch_up_start_return_while_a_large_cold_build_holds_main() {
    let f = Fixture::new("register-while-large-held");
    write(&f.root, "a.rs", "pub fn worktree_marker() {}\n");
    let gate = f.tree.root.join("release-cold-build");
    let guard = f.client(Some(&gate));
    let _release = ReleaseGate(gate.clone());
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    assert!(matches!(client.catch_up_start_in(f.base(), None), Err(WatchSyncError::NotHeld(_))));

    let large = f.tree.root.join("large");
    for n in 0..3 {
        write(&large, &format!("src/m{n}.rs"), &format!("pub fn large_marker_{n}() {{}}\n"));
    }
    git(&large, &["init", "-q"]);
    git(&large, &["add", "."]);
    git(&large, &["commit", "-q", "-m", "large"]);
    let large = std::fs::canonicalize(large).unwrap().to_string_lossy().into_owned();
    assert_eq!(client.ensure(&large, None), EnsureOutcome::Building { root: large.clone() });
    assert!(wait_until(|| builder_log(&f.state).iter().any(|line|
        line.ends_with(&format!(" job start cold-build {large}")))), "{:?}", builder_log(&f.state));
    held(client, &f);
    let before = builder_log(&f.state).len();

    answer_while_gated(&gate, || client.register(f.root(), f.base(), ProjectKind::Overlay)).unwrap();
    assert!(!builder_log(&f.state).iter().any(|line| line.contains(&format!(" job end cold-build {large}"))));
    answer_while_gated(&gate, || client.catch_up_start_in(f.root(), None)).unwrap();
    assert!(!builder_log(&f.state).iter().any(|line| line.contains(&format!(" job end cold-build {large}"))));
    assert!(wait_until(|| {
        let lines = builder_log(&f.state);
        ["open", "catch-up"].iter().all(|kind| lines[before..].iter().any(|line|
            line.ends_with(&format!(" job end {kind} {} ok", f.root()))))
    }), "{:?}", builder_log(&f.state));
    assert!(!builder_log(&f.state).iter().any(|line| line.contains(&format!(" job end cold-build {large}"))));
    assert!(!f.overlay().nodes_by_name("worktree_marker").unwrap().is_empty());
    std::fs::write(&gate, "").unwrap();
    assert!(wait_until(|| job_ended_ok(&f.state, "cold-build", &large)), "{:?}", builder_log(&f.state));
}

#[test]
fn zit_register_index_over_a_held_seeded_root_succeeds_and_reholds() {
    let f = Fixture::new("register-held-seeded-index");
    let guard = f.client(None);
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    held(client, &f);

    let record = client.register(f.root(), f.base(), ProjectKind::Index).unwrap();
    assert_eq!(record, registered_project_of(&f.state, &f.root).unwrap());
    let layer = project_layer_of(&f.state, &f.root).unwrap();
    assert_eq!((layer.root.as_str(), layer.kind, layer.base.as_str()), (f.root(), ProjectKind::Index, f.base()));
    assert!(wait_until(|| job_ended_ok(&f.state, "cold-build", f.root())), "{:?}", builder_log(&f.state));
    assert!(wait_until(|| client.pid().is_some() && writer_pid(&f.root) == client.pid()), "{:?}", builder_log(&f.state));
}

#[test]
fn zit_register_over_a_moving_base_answers_the_record_and_the_layer_waits_for_the_base() {
    let f = Fixture::new("register-open-failure");
    let guard = f.client(None);
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    held(client, &f);
    let base = Store::open_writer(&database_path(&f.base)).unwrap();
    base.begin_index_job(1).unwrap();
    base.close().unwrap();

    let record = client.register(f.root(), f.base(), ProjectKind::Overlay).unwrap();
    assert_eq!(record, registered_project_of(&f.state, &f.root).unwrap());
    let layer = project_layer_of(&f.state, &f.root).unwrap();
    assert_eq!((layer.root.as_str(), layer.kind, layer.base.as_str()), (f.root(), ProjectKind::Overlay, f.base()));
    assert!(wait_until(|| builder_log(&f.state).iter().any(|line|
        line.ends_with(&format!(" job start open {}", f.root())))), "rule 10: {:?}", builder_log(&f.state));
    assert!(matches!(client.layer_state_in(f.root(), None, false).unwrap(), Some(LayerState::Queued | LayerState::Running)), "rule 10: {:?}", builder_log(&f.state));
    assert_eq!(client.ensure(f.root(), None), EnsureOutcome::Building { root: f.root().into() });
    let base = Store::open_writer(&database_path(&f.base)).unwrap();
    base.finish_index_job(&Default::default(), &[], 1).unwrap();
    base.close().unwrap();
    assert!(wait_until(|| matches!(client.layer_state_in(f.root(), None, false), Ok(Some(LayerState::Built)))), "rule 10: {:?}", builder_log(&f.state));
    assert!(!builder_log(&f.state).iter().any(|line|
        line.contains(&format!(" job end open {} failed", f.root())) || line.contains("is being written")), "rule 10: {:?}", builder_log(&f.state));
}

struct ReleaseGate(PathBuf);

impl Drop for ReleaseGate {
    fn drop(&mut self) {
        let _ = std::fs::write(&self.0, "");
    }
}

fn answer_while_gated<T: Send>(gate: &Path, call: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        let (send, recv) = mpsc::channel();
        scope.spawn(move || { let _ = send.send(call()); });
        match recv.recv_timeout(LIMIT) {
            Ok(answer) => answer,
            Err(error) => {
                std::fs::write(gate, "").unwrap();
                panic!("request did not answer while the job was gated: {error}");
            }
        }
    })
}

fn with_root_job(f: &Fixture, client: &BuilderClient, gate: &Path, test: impl FnOnce()) {
    std::thread::scope(|scope| {
        let _release = ReleaseGate(gate.to_path_buf());
        scope.spawn(|| { let _ = client.index_in(f.root(), None, false); });
        assert!(wait_until(|| builder_log(&f.state).iter().any(|line|
            line.ends_with(&format!(" job start cold-build {}", f.root())))), "{:?}", builder_log(&f.state));
        test();
    });
}

#[test]
fn zit_register_during_root_job_returns_then_builds_the_layer() {
    let f = Fixture::new("register-root-job");
    write(&f.root, "a.rs", "pub fn worktree_marker() {}\n");
    let gate = f.tree.root.join("gate");
    let guard = f.client(Some(&gate));
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    held(client, &f);
    let before = builder_log(&f.state).len();
    with_root_job(&f, client, &gate, || {
        answer_while_gated(&gate, || client.register(f.root(), f.base(), ProjectKind::Overlay)).unwrap();
        assert!(!builder_log(&f.state)[before..].iter().any(|line|
            line.contains(&format!(" job end cold-build {}", f.root()))));
    });
    assert!(wait_until(|| builder_log(&f.state)[before..].iter().any(|line|
        line.ends_with(&format!(" job end open {} ok", f.root())))), "{:?}", builder_log(&f.state));
    let lines = builder_log(&f.state);
    let cold_end = lines[before..].iter().position(|line| line.ends_with(&format!(" job end cold-build {} failed: cancelled by overlay registration", f.root()))).unwrap();
    let open_end = lines[before..].iter().position(|line| line.ends_with(&format!(" job end open {} ok", f.root()))).unwrap();
    assert!(cold_end < open_end, "{lines:?}");
    assert!(!f.overlay().nodes_by_name("worktree_marker").unwrap().is_empty());
}

#[test]
fn zit_register_replaces_a_queued_layer_build() {
    let f = Fixture::new("register-replaces-queued");
    let gate = f.tree.root.join("gate");
    let guard = f.client(Some(&gate));
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    held(client, &f);
    let before = builder_log(&f.state).len();
    with_root_job(&f, client, &gate, || {
        for _ in 0..2 {
            answer_while_gated(&gate, || client.register(f.root(), f.base(), ProjectKind::Overlay)).unwrap();
        }
        assert!(!builder_log(&f.state)[before..].iter().any(|line|
            line.ends_with(&format!(" job start open {}", f.root()))));
    });
    assert!(wait_until(|| builder_log(&f.state)[before..].iter().any(|line|
        line.ends_with(&format!(" job end open {} ok", f.root())))), "{:?}", builder_log(&f.state));
    client.caught_up(f.root());
    assert_eq!(builder_log(&f.state)[before..].iter().filter(|line|
        line.ends_with(&format!(" job start open {}", f.root()))).count(), 1);
}

#[test]
fn zit_register_on_stopping_client_is_built_by_the_next_process() {
    let f = Fixture::new("register-stopping");
    let gate = f.tree.root.join("gate");
    let guard = f.client(Some(&gate));
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    held(client, &f);
    assert_eq!(client.ensure(f.base(), None), EnsureOutcome::Ready { root: f.base().into() });
    let before = builder_log(&f.state).len();
    with_root_job(&f, client, &gate, || {
        std::thread::scope(|scope| {
            let _release = ReleaseGate(gate.clone());
            scope.spawn(|| client.stop());
            assert!(wait_until(|| matches!(client.ensure(f.base(), None), EnsureOutcome::NoIndex { .. })));
            let record = answer_while_gated(&gate, || client.register(f.root(), f.base(), ProjectKind::Overlay)).unwrap();
            assert_eq!(record, registered_project_of(&f.state, &f.root).unwrap());
            let layer = project_layer_of(&f.state, &f.root).unwrap();
            assert_eq!((layer.root.as_str(), layer.kind, layer.base.as_str()), (f.root(), ProjectKind::Overlay, f.base()));
            std::fs::write(&gate, "").unwrap();
        });
    });
    drop(guard);
    let next = f.client(None);
    let client = next.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    assert!(wait_until(|| builder_log(&f.state)[before..].iter().any(|line|
        line.ends_with(&format!(" job end open {} ok", f.root())))), "{:?}", builder_log(&f.state));
    assert!(matches!(client.layer_state_in(f.root(), None, false).unwrap(), Some(LayerState::Built)));
}

#[test]
fn zit_layer_state_tracks_queued_running_and_built() {
    let f = Fixture::new("layer-state-progress");
    for n in 0..1_001 {
        write(&f.root, &format!("src/m{n}.rs"), &format!("pub fn marker_{n}() {{}}\n"));
    }
    let gate = f.tree.root.join("gate");
    let guard = f.client(Some(&gate));
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    held(client, &f);
    let before = builder_log(&f.state).len();
    with_root_job(&f, client, &gate, || {
        answer_while_gated(&gate, || client.register(f.root(), f.base(), ProjectKind::Overlay)).unwrap();
        assert!(matches!(answer_while_gated(&gate, || client.layer_state_in(f.root(), None, false)).unwrap(), Some(LayerState::Queued)));
        assert!(matches!(answer_while_gated(&gate, || client.queue_place_in(f.root(), None, false)).unwrap(), QueuePlace::Queued { .. }));
        std::fs::write(&gate, "").unwrap();
        assert!(wait_until(|| matches!(client.layer_state_in(f.root(), None, false), Ok(Some(LayerState::Running)))), "{:?}", builder_log(&f.state));
        assert!(builder_log(&f.state)[before..].iter().any(|line| line.ends_with(&format!(" job start open {}", f.root()))));
    });
    assert!(wait_until(|| builder_log(&f.state)[before..].iter().any(|line|
        line.ends_with(&format!(" job end open {} ok", f.root())))), "{:?}", builder_log(&f.state));
    assert!(matches!(client.layer_state_in(f.root(), None, false).unwrap(), Some(LayerState::Built)));
}

#[test]
fn zit_layer_state_keeps_failure_until_a_new_build_starts() {
    let f = Fixture::new("layer-state-failed");
    let guard = f.client(None);
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    held(client, &f);
    let base = Store::open_writer(&database_path(&f.base)).unwrap();
    let commit = base.metadata(::index::INDEXED_AT_COMMIT_KEY).unwrap().unwrap();
    base.set_metadata(::index::INDEXED_AT_COMMIT_KEY, "0000000000000000000000000000000000000001", 1).unwrap();
    base.close().unwrap();
    client.register(f.root(), f.base(), ProjectKind::Overlay).unwrap();
    assert!(wait_until(|| matches!(client.layer_state_in(f.root(), None, false), Ok(Some(LayerState::Failed { .. })))));
    let Some(LayerState::Failed { message }) = client.layer_state_in(f.root(), None, false).unwrap() else { panic!("expected failed layer") };
    assert!(message.contains("could not read the changes of"), "{message}");
    assert!(matches!(client.layer_state_in(f.root(), None, false).unwrap(), Some(LayerState::Failed { message: again }) if again == message), "rule 10: failure must persist until retry starts");
    let base = Store::open_writer(&database_path(&f.base)).unwrap();
    base.set_metadata(::index::INDEXED_AT_COMMIT_KEY, &commit, 1).unwrap();
    base.close().unwrap();
    let retry = builder_log(&f.state).len();
    assert_eq!(client.ensure(f.root(), None), EnsureOutcome::Building { root: f.root().into() });
    assert!(wait_until(|| builder_log(&f.state)[retry..].iter().any(|line|
        line.ends_with(&format!(" job start open {}", f.root())))), "rule 10: {:?}", builder_log(&f.state));
    assert!(wait_until(|| matches!(client.layer_state_in(f.root(), None, false), Ok(Some(LayerState::Built)))));
    assert_eq!(builder_log(&f.state)[retry..].iter().filter(|line|
        line.ends_with(&format!(" job start open {}", f.root()))).count(), 1);
}

fn gated_service(f: &Fixture, gate: &Path) -> (BuilderService, Receiver<String>, Arc<JobLines>) {
    std::fs::write(gate, "go").unwrap();
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&f.state, send, jobs.clone());
    let gate = gate.to_str().unwrap().to_owned();
    opts.env = Arc::new(move |name| (name == "CCTING_BUILDER_PROCESS_TEST_JOB_GATE").then(|| gate.clone()));
    (BuilderService::start(opts).unwrap(), messages, jobs)
}

fn reply(messages: &Receiver<String>, id: u64) -> serde_json::Value {
    loop {
        let value: serde_json::Value = serde_json::from_str(&messages.recv_timeout(LIMIT).unwrap()).unwrap();
        if value["id"] == id { return value; }
    }
}

#[test]
fn zit_gate_no_wait_register_index_during_open_then_reholds() {
    let f = Fixture::new("register-index-open-job-gate");
    let gate = f.tree.root.join("gate");
    let (service, messages, jobs) = gated_service(&f, &gate);
    std::fs::remove_file(&gate).unwrap();
    std::thread::scope(|scope| {
        let _release = ReleaseGate(gate.clone());
        scope.spawn(|| service.handle(BuilderRequest::Ensure {
            id: 1, project_path: f.root().into(), anchor_root: None, folder: None,
        }));
        assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.ends_with(&format!(" job start open {}", f.root())))));
        answer_while_gated(&gate, || service.handle(BuilderRequest::Register {
            id: 2, root: f.root().into(), base: f.base().into(), kind: ProjectKind::Index, folder: None,
        }));
        let answer = reply(&messages, 2);
        assert_eq!(answer["ok"], true, "{answer}");
        assert_eq!(project_layer_of(&f.state, &f.root).unwrap().kind, ProjectKind::Index);
        assert!(::builder::seed::read_seed_nonce(&f.root, None).is_some());
        assert!(!jobs.ended_ok("open", f.root()));
    });
    assert!(jobs.wait_ended_ok("cold-build", f.root()));
    assert!(wait_until(|| writer_pid(&f.root) == Some(std::process::id()) && service.freshness(&f.root).is_some()), "rule 10: writer not reheld");
    assert!(::builder::seed::read_seed_nonce(&f.root, None).is_none());
    service.stop(LIMIT);
}

#[test]
fn zit_gate_no_wait_catch_up_start_opens_unheld_overlay() {
    let f = Fixture::new("catch-up-start-unheld-overlay");
    let gate = f.tree.root.join("gate");
    let (service, messages, jobs) = gated_service(&f, &gate);
    service.handle(BuilderRequest::Register {
        id: 1, root: f.root().into(), base: f.base().into(), kind: ProjectKind::Overlay, folder: None,
    });
    assert_eq!(reply(&messages, 1)["ok"], true);
    assert!(jobs.wait_ended_ok("open", f.root()));
    service.handle(BuilderRequest::Release { id: 2, root: f.root().into(), folder: None });
    assert_eq!(reply(&messages, 2)["ok"], true);
    write(&f.root, "b.rs", "pub fn after_release() {}\n");
    git(&f.root, &["add", "b.rs"]);
    let before = jobs.all().len();
    std::fs::remove_file(&gate).unwrap();
    {
        let _release = ReleaseGate(gate.clone());
        answer_while_gated(&gate, || service.handle(BuilderRequest::CatchUpStart {
            id: 3, root: f.root().into(), folder: None,
        }));
        let answer = reply(&messages, 3);
        assert_eq!(answer["ok"], true, "{answer}");
        assert!(jobs.wait_for(|lines| lines[before..].iter().any(|line| line.ends_with(&format!(" job start open {}", f.root())))));
        assert!(f.overlay().nodes_by_name("after_release").unwrap().is_empty());
    }
    assert!(jobs.wait_for(|lines| lines[before..].iter().any(|line| line.ends_with(&format!(" job end catch-up {} ok", f.root())))), "rule 10: {:?}", jobs.all());
    assert!(!f.overlay().nodes_by_name("after_release").unwrap().is_empty());
    service.stop(LIMIT);
}

#[test]
fn zit_gate_no_wait_register_during_closing_hold() {
    let f = Fixture::new("register-closing-hold-job-gate");
    write(&f.root, "b.rs", "pub fn worktree_marker() {}\n");
    git(&f.root, &["add", "b.rs"]);
    let gate = f.tree.root.join("gate");
    let (service, messages, jobs) = gated_service(&f, &gate);
    service.handle(BuilderRequest::Ensure { id: 1, project_path: f.root().into(), anchor_root: None, folder: None });
    assert_eq!(reply(&messages, 1)["result"], serde_json::json!({"kind": "ready", "root": f.root()}));
    service.handle(BuilderRequest::CaughtUp { id: 2, root: f.root().into(), folder: None });
    assert_eq!(reply(&messages, 2)["ok"], true);
    assert!(service.freshness(&f.root).is_some());
    let before = jobs.all().len();
    std::fs::remove_file(&gate).unwrap();
    std::thread::scope(|scope| {
        let _release = ReleaseGate(gate.clone());
        scope.spawn(|| service.handle(BuilderRequest::Sync { id: 3, root: f.root().into(), folder: None }));
        assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.ends_with(&format!(" job start sync {}", f.root())))));
        scope.spawn(|| service.handle(BuilderRequest::Release { id: 4, root: f.root().into(), folder: None }));
        assert!(wait_until(|| service.freshness(&f.root).is_none()));
        let sync = reply(&messages, 3);
        assert_eq!(sync["ok"], false, "{sync}");
        assert_eq!(sync["errorName"], "Error", "{sync}");
        assert!(sync["error"].as_str().is_some_and(|message| message.contains("was released by the index builder")), "{sync}");
        answer_while_gated(&gate, || service.handle(BuilderRequest::Register {
            id: 5, root: f.root().into(), base: f.base().into(), kind: ProjectKind::Overlay, folder: None,
        }));
        let answer = reply(&messages, 5);
        assert_eq!(answer["ok"], true, "{answer}");
        let record = registered_project_of(&f.state, &f.root).unwrap();
        assert_eq!(answer["result"], serde_json::to_value(record).unwrap());
        let layer = project_layer_of(&f.state, &f.root).unwrap();
        assert_eq!((layer.root.as_str(), layer.kind, layer.base.as_str()), (f.root(), ProjectKind::Overlay, f.base()));
    });
    assert!(jobs.wait_for(|lines| lines[before..].iter().any(|line| line.ends_with(&format!(" job end open {} ok", f.root())))));
    assert!(!f.overlay().nodes_by_name("worktree_marker").unwrap().is_empty());
    service.stop(LIMIT);
}

#[test]
fn zit_gate_no_wait_ensure_built_overlay_while_open_is_gated() {
    let f = Fixture::new("ensure-built-overlay-job-gate");
    write(&f.root, "b.rs", "pub fn worktree_marker() {}\n");
    git(&f.root, &["add", "b.rs"]);
    let gate = f.tree.root.join("gate");
    let (service, messages, jobs) = gated_service(&f, &gate);
    service.handle(BuilderRequest::Register {
        id: 1, root: f.root().into(), base: f.base().into(), kind: ProjectKind::Overlay, folder: None,
    });
    assert_eq!(reply(&messages, 1)["ok"], true);
    assert!(jobs.wait_ended_ok("open", f.root()));
    assert!(wait_until(|| service.queue_state().running.is_empty()));
    service.handle(BuilderRequest::LayerState { id: 2, root: f.root().into(), folder: None, ask: false });
    assert_eq!(reply(&messages, 2)["result"], serde_json::to_value(LayerState::Built).unwrap());
    service.handle(BuilderRequest::Release { id: 3, root: f.root().into(), folder: None });
    assert_eq!(reply(&messages, 3)["ok"], true);
    let before = jobs.all().len();
    std::fs::remove_file(&gate).unwrap();
    {
        let _release = ReleaseGate(gate.clone());
        answer_while_gated(&gate, || service.handle(BuilderRequest::Ensure {
            id: 4, project_path: f.root().into(), anchor_root: None, folder: None,
        }));
        let answer = reply(&messages, 4);
        assert_eq!(answer["ok"], true, "{answer}");
        assert_eq!(answer["result"], serde_json::json!({"kind": "ready", "root": f.root()}));
        assert!(jobs.wait_for(|lines| lines[before..].iter().any(|line| line.ends_with(&format!(" job start open {}", f.root())))));
        assert!(!jobs.all()[before..].iter().any(|line| line.contains(&format!(" job end open {}", f.root()))));
        assert!(!f.overlay().nodes_by_name("worktree_marker").unwrap().is_empty());
        assert!(!f.overlay().nodes_by_name("base_marker").unwrap().is_empty());
    }
    assert!(jobs.wait_for(|lines| lines[before..].iter().any(|line| line.ends_with(&format!(" job end open {} ok", f.root())))));
    service.stop(LIMIT);
}

#[test]
fn zit_ensure_unbuilt_overlay_returns_building_while_root_job_runs() {
    let f = Fixture::new("ensure-unbuilt-overlay");
    let gate = f.tree.root.join("gate");
    let guard = f.client(Some(&gate));
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    held(client, &f);
    let before = builder_log(&f.state).len();
    with_root_job(&f, client, &gate, || {
        answer_while_gated(&gate, || client.register(f.root(), f.base(), ProjectKind::Overlay)).unwrap();
        let answer = answer_while_gated(&gate, || client.ensure(f.root(), None));
        assert_eq!(answer, EnsureOutcome::Building { root: f.root().into() });
        assert!(!builder_log(&f.state)[before..].iter().any(|line|
            line.contains(&format!(" job end cold-build {}", f.root()))));
    });
}

#[test]
fn zit_gate_no_wait_status_reads_running_open_independently_of_ensure_timeout() {
    let f = Fixture::new("status-running-open");
    let gate = f.tree.root.join("gate");
    let mut options = client_options(&f.state, LIMIT);
    options.timings.ensure_timeout = Duration::ZERO;
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    options.envs.push(("CCTING_BUILDER_PROCESS_TEST_JOB_GATE".into(), gate.clone().into()));
    let guard = TestClient::start(options);
    let client = guard.client.as_ref().unwrap();
    std::thread::scope(|scope| {
        let _release = ReleaseGate(gate.clone());
        client.register(f.root(), f.base(), ProjectKind::Overlay).unwrap();
        assert!(wait_until(|| builder_log(&f.state).iter().any(|line|
            line.ends_with(&format!(" job start open {}", f.root())))));
        let (send, recv) = mpsc::channel();
        let root = f.root();
        scope.spawn(move || {
            let state = client.layer_state_in(root, None, false);
            let place = client.queue_place_in(root, None, false);
            let _ = send.send((state, place));
        });
        assert_eq!(
            recv.recv_timeout(Duration::from_secs(5)).unwrap(),
            (Ok(Some(LayerState::Running)), Ok(QueuePlace::NotQueued))
        );
    });
}

fn gated_client(f: &Fixture, gate: &Path) -> TestClient {
    let mut options = client_options(&f.state, LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    options.envs.push(("CCTING_BUILDER_PROCESS_TEST_JOB_GATE".into(), gate.into()));
    TestClient::start(options)
}

fn cold_started(f: &Fixture, root: &str) -> bool {
    builder_log(&f.state).iter().any(|line| line.ends_with(&format!(" job start cold-build {root}")))
}

fn register_over_build(f: &Fixture, client: &BuilderClient, gate: &Path, cancelled: Receiver<WatchSyncError>) {
    let record = answer_while_gated(gate, || client.register_in(f.root(), f.base(), ProjectKind::Overlay, None)).unwrap();
    assert_eq!(record, registered_project_of(&f.state, &f.root).unwrap());
    assert!(matches!(cancelled.recv_timeout(LIMIT).unwrap(), WatchSyncError::NotHeld(_)));
    assert!(wait_until(|| writer_pid(&f.root).is_none()
        && !::host_lock::writer::writer_pid_path(&f.root, ::host_lock::writer::REBUILD_LOCK_FILE).exists()
        && !database_path(&f.root).exists()), "{:?}", builder_log(&f.state));
}

#[test]
fn zit_register_cancels_queued_cold_build_before_base_runner_is_free() {
    let f = Fixture::new("register-cancel-queued");
    ::index::discard_project_index(&database_path(&f.root)).unwrap();
    write(&f.root, "a.rs", "pub fn queued_marker() {}\n");
    let gate = f.tree.root.join("gate");
    let mut options = client_options(&f.state, LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    options.envs.push(("CCTING_BUILDER_PROCESS_TEST_JOB_GATE".into(), gate.clone().into()));
    options.envs.push(("CCTING_LAYER_JOBS".into(), "1".into()));
    let guard = TestClient::start(options);
    let client = guard.client.as_ref().unwrap();
    std::thread::scope(|scope| {
        let _release = ReleaseGate(gate.clone());
        scope.spawn(|| client.index_in(f.base(), None, false).unwrap());
        assert!(wait_until(|| cold_started(&f, f.base())));
        let (send, cancelled) = mpsc::channel();
        let root = f.root();
        scope.spawn(move || send.send(client.init_in(root, None).unwrap_err()).unwrap());
        assert!(wait_until(|| matches!(client.queue_place_in(root, None, false), Ok(QueuePlace::Queued { .. }))));
        register_over_build(&f, client, &gate, cancelled);
        assert!(!job_ended_ok(&f.state, "cold-build", f.base()));
    });
    assert!(wait_until(|| job_ended_ok(&f.state, "open", f.root())), "{:?}", builder_log(&f.state));
    assert!(!cold_started(&f, f.root()));
    assert!(!f.overlay().nodes_by_name("queued_marker").unwrap().is_empty());
}

#[test]
fn zit_register_cancels_running_cold_build_and_hands_its_slot_to_the_fourth() {
    let f = Fixture::new("register-cancel-running");
    write(&f.root, "a.rs", "pub fn running_marker() {}\n");
    let gate = f.tree.root.join("gate");
    let guard = gated_client(&f, &gate);
    let client = guard.client.as_ref().unwrap();
    let others = ["second", "third", "fourth"].map(|name| {
        let repo = f.tree.root.join(name);
        write(&repo, "a.rs", "pub fn independent() {}\n");
        git(&repo, &["init", "-q"]);
        std::fs::canonicalize(repo).unwrap().to_string_lossy().into_owned()
    });
    std::thread::scope(|scope| {
        let _release = ReleaseGate(gate.clone());
        let (send, cancelled) = mpsc::channel();
        let root = f.root();
        scope.spawn(move || send.send(client.index_in(root, None, false).unwrap_err()).unwrap());
        assert!(wait_until(|| cold_started(&f, root)));
        for repo in &others[..2] {
            scope.spawn(move || client.init_in(repo, None).unwrap());
            assert!(wait_until(|| cold_started(&f, repo)));
        }
        scope.spawn(|| client.init_in(&others[2], None).unwrap());
        assert!(wait_until(|| matches!(client.queue_place_in(&others[2], None, false), Ok(QueuePlace::Queued { .. }))));
        register_over_build(&f, client, &gate, cancelled);
        assert!(!job_ended_ok(&f.state, "cold-build", root));
        let log = builder_log(&f.state);
        assert!(log.iter().any(|line| line.contains(&format!(" job end cold-build {root} failed: cancelled"))), "{log:?}");
        assert!(wait_until(|| cold_started(&f, &others[2])));
        assert!(others.iter().all(|repo| !job_ended_ok(&f.state, "cold-build", repo)));
    });
    assert!(wait_until(|| job_ended_ok(&f.state, "open", f.root())), "{:?}", builder_log(&f.state));
    assert!(!f.overlay().nodes_by_name("running_marker").unwrap().is_empty());
}

#[test]
fn zit_first_register_replaces_a_remembered_build_and_starts_the_layer_without_another_call() {
    let f = Fixture::new("register-remembered-build");
    let gate = f.tree.root.join("gate");
    let guard = gated_client(&f, &gate);
    let client = guard.client.as_ref().unwrap();
    let root = f.root();
    std::thread::scope(|scope| {
        let _release = ReleaseGate(gate.clone());
        let build = scope.spawn(|| client.index_in(root, None, false));
        assert!(wait_until(|| cold_started(&f, root)));
        assert_eq!(client.ensure(root, None), EnsureOutcome::Building { root: root.into() });
        let pid = client.pid().unwrap();
        client.register_in(root, f.base(), ProjectKind::Overlay, None).unwrap();
        assert!(wait_until(|| builder_log(&f.state).iter().any(|line|
            line.ends_with(&format!(" job start open {root}")))));
        assert_eq!(client.pid(), Some(pid));
        assert_eq!(client.layer_state_in(root, None, false), Ok(Some(LayerState::Running)));
        assert!(matches!(build.join().unwrap(), Err(WatchSyncError::NotHeld(_))));
    });
    assert!(wait_until(|| job_ended_ok(&f.state, "open", root)));
    assert_eq!(client.ensure(root, None), EnsureOutcome::Ready { root: root.into() });
}

#[test]
fn zit_register_reports_the_queued_layer_not_the_cancelled_index_open() {
    let f = Fixture::new("register-cancelled-open");
    let (send, messages) = mpsc::channel();
    let jobs = Arc::new(JobLines::default());
    let mut opts = options(&f.state, send, jobs.clone());
    opts.timing.open_wait = Duration::ZERO;
    let gate = Arc::new(std::sync::Mutex::new(()));
    let runner = gate.clone();
    opts.env = Arc::new(move |name| {
        if name == "CCTING_BUILDER_PROCESS_TEST_JOB_GATE" {
            drop(runner.lock().unwrap());
        }
        None
    });
    let service = BuilderService::start(opts).unwrap();
    let paused = gate.lock().unwrap();
    let root = f.root();
    service.handle(BuilderRequest::Ensure { id: 1, project_path: root.into(), anchor_root: None, folder: None });
    assert!(jobs.wait_for(|lines| lines.iter().any(|line| line.ends_with(&format!(" job start open {root}")))));
    ::index::discard_project_index(&database_path(&f.root)).unwrap();
    service.handle(BuilderRequest::Register {
        id: 2, root: root.into(), base: f.base().into(), kind: ProjectKind::Overlay, folder: None,
    });
    assert_eq!(reply(&messages, 2)["ok"], true);
    service.handle(BuilderRequest::LayerState { id: 3, root: root.into(), folder: None, ask: false });
    let layer = reply(&messages, 3);
    service.handle(BuilderRequest::QueuePlace { id: 4, root: root.into(), folder: None, ask: false });
    let place = reply(&messages, 4);
    drop(paused);
    assert_eq!(layer["result"]["state"], "queued");
    assert_eq!((&place["result"]["place"], &place["result"]["jobsAhead"]), (&serde_json::json!("queued"), &serde_json::json!(0)));
    assert!(jobs.wait_ended_ok("open", root));
    service.handle(BuilderRequest::QueuePlace { id: 5, root: root.into(), folder: None, ask: false });
    assert_eq!(reply(&messages, 5)["result"]["place"], "notQueued");
    assert!(!jobs.all().iter().any(|line| line.ends_with(&format!(" job start catch-up {root}"))));
    service.stop(LIMIT);
}
