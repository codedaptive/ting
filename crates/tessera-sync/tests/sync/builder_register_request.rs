//! Registration through a real builder holding a seeded worktree.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ::builder_registry::{layer_path, project_layer_of, register_project, registered_project_of, RegisterOptions, PROJECT_FLAG_SEEDED};
use index_data::ProjectKind;
use ::builder_seed::{read_seed_nonce, seed_from_sibling, SEED_NONCE_KEY};
use ::builder_queue::{BuilderQueue, SystemClock};
use ::builder_protocol::EnsureOutcome;
use ::builder_process_client::BuilderClient;
use ::host_lock_writer::{read_writer_lock, WRITER_LOCK_FILE};
use ::host_lock_rebuild::REBUILD_LOCK_FILE;
use ::store_location::database_path;
use ::store_overlay::LayeredStore;
use ::store_handle::Store;
use ::watch_sync_errors::WatchSyncError;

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
        let vcs = ::ccvcslib::GitVcs::default();
        let store = Store::open_writer(&database_path(&base)).unwrap();
        let opts = ::index_types::IndexOptions { git: Some(&vcs), ..Default::default() };
        assert!(::index_build::index_repo(&base, &store, &opts, &mut ::index_search::NoSearchSink, &mut |_| {}, None).unwrap().success);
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

mod replies;
use replies::*;

mod requests;

pub(crate) fn nested(cases: &mut crate::Cases) {
    nested_index_layer_cases(cases);
}

pub(crate) fn cases(cases: &mut crate::Cases) {
    requests::cases(cases);
}
