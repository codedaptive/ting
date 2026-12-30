// codechi:test zit
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use ::builder::{BuilderRequest, BuilderService, BuilderServiceOptions, BuilderTimings, BuilderToServer, SystemClock, UnboundedReservations};
use ::host_lock::fault_log::{Fault, FaultLog};
use ::server_core::projects::ProjectHandle;
use ::shared::test_support::TempDir;
use ::source_files::DiskFileSource;
use ::store::location::search_index_file_path;
use ::store::registry::{Registry, StoreState};
use ::tool_status::handlers::status::{handle_status, StatusLineage};
use ::tool_support::project::open_indexed_project_over_own_layer::open_indexed_project_over_own_layer;
use ::tool_support::project::with_indexed_project::with_indexed_project;
use ::watch_sync::WatchSyncOptions;
use ::watcher::{WatchOptions, WatchProbe};
use serde_json::{json, Map, Value};

use crate::blast_repo::BlastRepo;

const HANG_GUARD: Duration = Duration::from_secs(600);

struct NoFaults;

impl FaultLog for NoFaults {
    fn record(&self, _: &Fault) {}
}

struct Service {
    service: BuilderService,
    messages: Receiver<String>,
    next_id: u64,
}

impl Service {
    fn start(state: &Path, home: &Path) -> Self {
        let (send, messages) = mpsc::channel();
        let send = Mutex::new(send);
        let service = BuilderService::start(BuilderServiceOptions {
            state_dir: state.to_path_buf(),
            home: Some(home.to_path_buf()),
            send: Arc::new(move |message: &BuilderToServer| {
                let _ = send.lock().unwrap().send(message.to_line());
            }),
            job_log: Arc::new(|_: &str| {}),
            log: Arc::new(|_: &str| {}),
            fault_log: Arc::new(NoFaults),
            watch_options: Arc::new(|| {
                let mut env = HashMap::new();
                env.insert("CCTING_NO_WATCH".into(), "1".into());
                let probe = WatchProbe { env: Some(env), is_wsl: Some(false) };
                let watch = WatchOptions { debounce: Duration::from_millis(200), probe, ..WatchOptions::default() };
                WatchSyncOptions { watch, ..WatchSyncOptions::default() }
            }),
            timing: BuilderTimings {
                open_wait: Duration::from_secs(60),
                own_retry: Duration::from_millis(50),
                poll: Duration::from_millis(20),
                ..BuilderTimings::default()
            },
            clock: Arc::new(SystemClock),
            housekeeping: None,
            worker: None,
            reservations: Arc::new(UnboundedReservations::default()),
            env: Arc::new(|name: &str| std::env::var(name).ok()),
        }).unwrap();
        Self { service, messages, next_id: 0 }
    }

    fn ensure(&mut self, root: &Path) -> Value {
        self.next_id += 1;
        self.service.handle(serde_json::from_value::<BuilderRequest>(json!({
            "id": self.next_id, "op": "ensure", "projectPath": root.to_str().unwrap()
        })).unwrap());
        loop {
            let reply: Value = serde_json::from_str(&self.messages.recv_timeout(HANG_GUARD).unwrap()).unwrap();
            if reply["id"] == self.next_id {
                return reply;
            }
        }
    }
}

impl Service {
    fn ready(&mut self, root: &Path) {
        let deadline = Instant::now() + HANG_GUARD;
        loop {
            let reply = self.ensure(root);
            assert_eq!(reply["ok"], true, "{reply}");
            if reply["result"]["kind"] == "ready" {
                return;
            }
            assert!(Instant::now() < deadline, "{} did not become ready: {reply}", root.display());
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for Service {
    fn drop(&mut self) {
        self.service.stop(Duration::from_secs(60));
    }
}

struct OwnLayerFixture {
    handle: Arc<dyn ProjectHandle>,
    own_file: PathBuf,
    root_graph_file: PathBuf,
    _service: Service,
    _tree: TempDir,
    _repo: BlastRepo,
}

fn own_layer_fixture() -> OwnLayerFixture {
    let repo = BlastRepo::new("indexed-project-own-layer");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.git(&["config", "ccvcslib.trunk", "main"]);
    repo.commit("main");
    let tree = TempDir::new("indexed-project-own-layer-state");
    let child = tree.path.join("child");
    repo.git(&["worktree", "add", "-q", "-b", "child", child.to_str().unwrap(), "main"]);
    repo.git(&["config", "branch.child.ccvcslibparent", "main"]);
    std::fs::write(child.join("src/caller.rs"), "use crate::target;\npub fn caller_in_own() { target(); }\n").unwrap();
    repo.git(&["-C", child.to_str().unwrap(), "add", "src/caller.rs"]);
    repo.git(&["-C", child.to_str().unwrap(), "commit", "-q", "-m", "child"]);
    let state = tree.path.join("state");
    let mut service = Service::start(&state, &tree.path);
    service.ready(&child);

    let registry = Registry::open(&state).unwrap().read().unwrap();
    let record = registry.own_layers.iter()
        .find(|layer| layer.key.folder == child.to_str().unwrap()).unwrap();
    let current = record.current_generation.unwrap();
    let generation = record.generations.iter().find(|generation| generation.generation == current).unwrap();
    assert_eq!(generation.state, StoreState::Published);
    let own_file = generation.file.canonicalize().unwrap();
    assert!(search_index_file_path(&own_file).is_file(), "own layer search index missing");
    let opened = ::builder::open_own_view_with_root_graph(&state, &child, None).unwrap().unwrap();
    assert!(search_index_file_path(&opened.root_graph_file).is_file(), "root graph search index missing");
    let handle = open_indexed_project_over_own_layer(
        &child, opened.view, opened.root_graph, &opened.root_graph_file, Arc::new(DiskFileSource),
    ).unwrap();
    OwnLayerFixture {
        handle,
        own_file,
        root_graph_file: opened.root_graph_file,
        _service: service,
        _tree: tree,
        _repo: repo,
    }
}

#[test]
fn zit_indexed_project_over_own_layer_answers_across_layers() {
    let fixture = own_layer_fixture();
    with_indexed_project(fixture.handle.as_ref(), |project| {
        assert!(project.has_base());
        assert_eq!(project.db_path().canonicalize().unwrap(), fixture.own_file);
        assert!(project.search().unwrap().is_some());
        for name in ["target", "caller_in_own"] {
            let hits = project.search_nodes(name, &[], 10).unwrap();
            assert!(hits.iter().any(|hit| hit.node.name == name), "search {name}: {:?}",
                hits.iter().map(|hit| &hit.node.name).collect::<Vec<_>>());
        }
        let result = ::tool_nav::handlers::callers::handle_callers::handle_callers(
            project, json!({"symbol": "target", "format": "json"}).as_object().unwrap(), None,
        );
        let answer = &result.content[0].text;
        assert!(!result.is_error, "{answer}");
        let value: Value = serde_json::from_str(answer).unwrap();
        assert!(value["callers"].as_array().unwrap().iter().any(|caller| caller["name"] == "caller_in_own"), "{answer}");
    }).unwrap();
}

#[test]
fn zit_indexed_project_over_own_layer_status_backend_reports_the_own_search_file() {
    for (label, own_present, expected) in [
        (
            "own search file present",
            true,
            "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar",
        ),
        (
            "own search file removed, root kept",
            false,
            "**Backend:** PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)",
        ),
    ] {
        let fixture = own_layer_fixture();
        let root_search = search_index_file_path(&fixture.root_graph_file);
        assert!(root_search.is_file(), "{label}: root search file missing");
        let own_search = search_index_file_path(&fixture.own_file);
        if !own_present {
            std::fs::remove_file(&own_search).unwrap();
        }
        assert_eq!(own_search.is_file(), own_present, "{label}: own search file state");
        with_indexed_project(fixture.handle.as_ref(), |project| {
            let result = handle_status(project, &Map::new(), None, StatusLineage::NotRead);
            let answer = &result.content[0].text;
            assert!(!result.is_error, "{label}: {answer}");
            let backend = answer.lines().find(|line| line.starts_with("**Backend:**"));
            assert_eq!(backend, Some(expected), "{label}: {answer}");
        }).unwrap();
    }
}
