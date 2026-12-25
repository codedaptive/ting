// codechi:test zit

use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use ::builder::registry::{project_layer_of, register_project, registered_project_of, ProjectKind, RegisterOptions};
use ::builder::EnsureOutcome;
use ::builder_process::BuilderClient;
use ::store::location::database_path;
use ::store::Store;

use crate::builder_process_support::{builder_log, client_options, force_kill, job_ended_ok, wait_until, writer_pid, BUILDER_NO_WATCH, LIMIT};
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
        let store = Store::open_writer(&database_path(&root)).unwrap();
        let opts = ::index::IndexOptions { git: Some(&vcs), ..Default::default() };
        assert!(::index::index_repo(&root, &store, &opts, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
        store.close().unwrap();
        let state = tree.root.join("state");
        register_project(&state, &root, &RegisterOptions::default()).unwrap();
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

fn held(client: &BuilderClient, f: &Fixture) -> Sender<()> {
    assert_eq!(client.ensure(f.root(), None), EnsureOutcome::Ready { root: f.root().into() });
    let pid = client.pid().unwrap();
    let guard = hang_guard(pid);
    client.caught_up(f.root());
    assert_eq!(writer_pid(&f.root), Some(pid));
    guard
}

macro_rules! register_case {
    ($name:ident, $kind:ident) => {
        mod $name {
            use super::*;

            #[test]
            fn zit_register_records_nothing_and_stops_nothing() {
                let f = Fixture::new(stringify!($name));
                let gate = f.tree.root.join("release-cold-build");
                let guard = f.client(Some(&gate));
                let client = guard.client.as_ref().unwrap();
                let _hang = hang_guard(client.pid().unwrap());
                let _held = held(client, &f);
                assert!(project_layer_of(&f.state, &f.root).is_none());
                assert!(database_path(&f.root).exists());
                let before = registered_project_of(&f.state, &f.root);
                assert!(before.is_some());
                let log_start = builder_log(&f.state).len();

                let (started, answer, layer, record, drops, build) = std::thread::scope(|scope| {
                    let build = scope.spawn(|| client.index_in(f.root(), None, false));
                    let started = wait_until(|| builder_log(&f.state)[log_start..].iter().any(|line|
                        line.ends_with(&format!(" job start cold-build {}", f.root()))));
                    let (send, receive) = mpsc::channel();
                    let root = f.root();
                    let base = f.base();
                    scope.spawn(move || { let _ = send.send(client.register(root, base, ProjectKind::$kind)); });
                    let answer = receive.recv_timeout(LIMIT);
                    let layer = project_layer_of(&f.state, &f.root);
                    let record = registered_project_of(&f.state, &f.root);
                    let drops = std::fs::read_dir(f.state.join("project-layers")).ok().into_iter().flatten()
                        .map(|entry| entry.unwrap().path())
                        .filter(|path| path.extension().is_some_and(|ext| ext == "drop-index"))
                        .collect::<Vec<_>>();
                    std::fs::write(&gate, "").unwrap();
                    (started, answer, layer, record, drops, build.join().unwrap())
                });
                assert!(started, "{:?}", builder_log(&f.state));
                assert_eq!(answer.unwrap().unwrap().root, f.root());
                assert!(layer.is_none(), "unexpected layer: {layer:?}");
                assert_eq!(record, before);
                assert!(drops.is_empty(), "unexpected drop-index files: {drops:?}");
                let build = build.unwrap();
                assert!(build.success, "{build:?}");
                assert!(wait_until(|| job_ended_ok(&f.state, "cold-build", f.root())), "{:?}", builder_log(&f.state));
                client.stop();
                let lines = builder_log(&f.state);
                assert!(!lines[log_start..].iter().any(|line|
                    line.ends_with(&format!(" job start open {}", f.root()))), "{lines:?}");
                assert!(project_layer_of(&f.state, &f.root).is_none());
                assert_eq!(registered_project_of(&f.state, &f.root), before);
                assert!(std::fs::read_dir(f.state.join("project-layers")).ok().into_iter().flatten()
                    .all(|entry| entry.unwrap().path().extension().is_none_or(|ext| ext != "drop-index")));
                assert!(database_path(&f.root).exists());
            }
        }
    };
}
register_case!(overlay, Overlay);
register_case!(index, Index);

