// codechi:test zit

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use ::builder::registry::{project_layer_of, register_project, registered_project_of, ProjectKind, RegisterOptions};
use ::builder::seed::seed_from_sibling;
use ::builder::EnsureOutcome;
use ::builder_process::BuilderClient;
use ::store::location::database_path;
use ::store::{LayeredStore, Store};
use ::watch_sync::WatchSyncError;

use crate::builder_process_support::{builder_log, client_options, force_kill, job_ended_ok, wait_until, writer_pid, BUILDER_NO_WATCH};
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
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    assert!(matches!(client.catch_up_start_in(f.base(), None), Err(WatchSyncError::NotHeld(_))));

    let large = f.tree.root.join("large");
    for n in 0..1_001 {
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

    client.register(f.root(), f.base(), ProjectKind::Overlay).unwrap();
    assert!(!builder_log(&f.state).iter().any(|line| line.contains(&format!(" job end cold-build {large}"))));
    client.catch_up_start_in(f.root(), None).unwrap();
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
fn zit_register_over_a_moving_base_answers_the_record_and_ensure_reports_the_failure() {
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
    assert!(wait_until(|| builder_log(&f.state).iter().any(|line| line.contains(&format!(
        "Could not hold {}: the base of {} is being written; its overlay is not current yet", f.root(), f.root()
    )))), "{:?}", builder_log(&f.state));
    assert_eq!(client.ensure(f.root(), None), EnsureOutcome::Building { root: f.root().into() });
}
