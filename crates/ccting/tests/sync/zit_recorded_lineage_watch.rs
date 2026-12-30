// codechi:test zit
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};

use ::builder::{BuilderRequest, BuilderService};
use ::repo_state::GitVcs;
use ::store::location::database_path;
use ::store::registry::{Registry, StoreState};
use ::store::Store;
use serde_json::{json, Value};

use crate::builder_process_support::{wait_for, LIMIT};
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write, TempTree};

struct Fixture {
    _tree: TempTree,
    state: PathBuf,
    zone: PathBuf,
    request: PathBuf,
    zone_commit: String,
}

impl Fixture {
    fn new(name: &str) -> Self {
        let tree = temp_tree(name);
        let root = tree.root.join("root");
        write(&root, "root.rs", "pub fn root_marker() {}\n");
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["config", "ccvcslib.trunk", "main"]);
        git(&root, &["add", "."]);
        git(&root, &["commit", "-q", "-m", "root"]);
        let zone = tree.root.join("zone");
        git(&root, &["worktree", "add", "-q", "-b", "zone", zone.to_str().unwrap()]);
        git(&root, &["config", "branch.zone.ccvcslibparent", "main"]);
        write(&zone, "zone.rs", "pub fn zone_marker() {}\n");
        git(&zone, &["add", "zone.rs"]);
        git(&zone, &["commit", "-q", "-m", "zone"]);
        let zone_commit = git(&zone, &["rev-parse", "HEAD"]);
        let request = tree.root.join("request-one");
        git(&zone, &["worktree", "add", "-q", "-b", "request-one", request.to_str().unwrap(), "zone"]);
        git(&root, &["config", "branch.request-one.ccvcslibparent", "zone"]);
        write(&request, "request.rs", "pub fn request_marker() {}\n");
        git(&request, &["add", "request.rs"]);
        git(&request, &["commit", "-q", "-m", "request-one"]);
        let vcs = GitVcs::default();
        let index_options = crate::support::options(&vcs);
        let base = Store::open_writer(&database_path(&root)).unwrap();
        assert!(::index::index_repo(&root, &base, &index_options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
        let (_, built) = ::index::overlay::catch_up_overlay(
            &database_path(&zone), &|| Ok(Box::new(Store::open_reader(&database_path(&root)).unwrap())),
            &vcs, &zone, &index_options, &mut |_| {}, None,
        ).unwrap();
        assert!(built.is_some_and(|result| result.success));
        base.close().unwrap();
        let state = tree.root.join("state");
        Self { _tree: tree, state, zone, request, zone_commit }
    }

    fn move_zone(&self) -> String {
        write(&self.zone, "zone.rs", "pub fn zone_after_move() {}\n");
        git(&self.zone, &["add", "zone.rs"]);
        git(&self.zone, &["commit", "-q", "-m", "move zone"]);
        git(&self.zone, &["rev-parse", "HEAD"])
    }
}

struct Driver {
    service: BuilderService,
    messages: mpsc::Receiver<String>,
    jobs: Arc<JobLines>,
    logs: Arc<Mutex<Vec<String>>>,
    next_id: u64,
}

impl Driver {
    fn start(f: &Fixture) -> Self {
        let (send, messages) = mpsc::channel();
        let jobs = Arc::new(JobLines::default());
        let logs = Arc::new(Mutex::new(Vec::new()));
        let mut opts = options(&f.state, send, jobs.clone());
        let captured = logs.clone();
        opts.log = Arc::new(move |line: &str| captured.lock().unwrap().push(line.to_owned()));
        let service = BuilderService::start(opts).unwrap();
        Self { service, messages, jobs, logs, next_id: 0 }
    }

    fn request(&mut self, op: &str, fields: Value) -> Value {
        self.next_id += 1;
        let mut request = json!({"id": self.next_id, "op": op});
        request.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
        self.service.handle(serde_json::from_value::<BuilderRequest>(request).unwrap());
        loop {
            let reply: Value = serde_json::from_str(&self.messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
            if reply["id"] == self.next_id {
                assert_eq!(reply["ok"], true, "{reply}");
                return reply;
            }
        }
    }

    fn ensure_layer(&mut self, f: &Fixture) -> Value {
        let reply = self.request("ensure", json!({"projectPath": f.request}));
        assert_eq!(reply["result"]["kind"], "building");
        assert!(self.jobs.wait_ended_ok("open", f.request.to_str().unwrap()), "{:?}", self.jobs.all());
        assert!(wait_for(|| Registry::open(&f.state).and_then(|registry| registry.read())
            .is_ok_and(|registry| registry.jobs.is_empty())));
        wait_graph(&f.state, &f.zone_commit);
        reply
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        self.service.stop(LIMIT);
    }
}

fn wait_graph(state: &Path, commit: &str) {
    assert!(wait_for(|| Registry::open(state).and_then(|registry| registry.read()).is_ok_and(|registry|
        registry.graphs.iter().any(|graph| graph.commit == commit && graph.state == StoreState::Published)
    )), "graph for {commit} did not publish");
}

fn assert_one_preparation(jobs: &JobLines, state: &Path, mark: usize, request: &Path) {
    assert!(jobs.wait_for(|lines| lines[mark..].iter().any(|line| line.contains(" job end prepare-graph "))));
    assert!(wait_for(|| Registry::open(state).and_then(|registry| registry.read())
        .is_ok_and(|registry| registry.jobs.is_empty())));
    let lines = jobs.all();
    let after = &lines[mark..];
    assert_eq!(after.iter().filter(|line| line.contains(" job start prepare-graph ")).count(), 1, "{after:?}");
    assert!(!after.iter().any(|line| line.ends_with(request.to_str().unwrap())), "{after:?}");
}

#[test]
fn zit_unheld_recorded_lineage_move_queues_one_preparation() {
    let f = Fixture::new("unheld-recorded-lineage-move");
    let mut driver = Driver::start(&f);
    let reply = driver.ensure_layer(&f);
    let snapshot = || {
        let state = Registry::open(&f.state).unwrap().read().unwrap();
        let layer = state.own_layers.iter().find(|layer| layer.key.folder == f.request.to_str().unwrap()).unwrap();
        let generation = layer.current_generation.unwrap();
        let pins = layer.generations.iter().find(|record| record.generation == generation).unwrap().pins.clone();
        (generation, pins)
    };
    let before = snapshot();
    driver.request("release", json!({"root": reply["result"]["root"], "folder": null}));
    let mark = driver.jobs.all().len();
    let moved = f.move_zone();
    wait_graph(&f.state, &moved);
    assert_one_preparation(&driver.jobs, &f.state, mark, &f.request);
    assert_eq!(snapshot(), before);
}

#[test]
fn zit_recorded_folder_whose_lineage_changes_watches_its_new_lineage() {
    let f = Fixture::new("recorded-lineage-changes");
    let root = f._tree.root.join("root");
    let side = f._tree.root.join("side");
    git(&root, &["worktree", "add", "-q", "-b", "side", side.to_str().unwrap(), "main"]);
    git(&root, &["config", "branch.side.ccvcslibparent", "main"]);
    git(&root, &["config", "branch.side-over-zone.ccvcslibparent", "zone"]);
    write(&side, "side.rs", "pub fn side_marker() {}\n");
    git(&side, &["add", "side.rs"]);
    git(&side, &["commit", "-q", "-m", "side"]);

    let mut driver = Driver::start(&f);
    let request = driver.ensure_layer(&f);
    driver.request("removeIndex", json!({"root": request["result"]["root"], "folder": null}));
    let reply = driver.request("ensure", json!({"projectPath": side}));
    assert_eq!(reply["result"]["kind"], "building");
    assert!(driver.jobs.wait_ended_ok("open", side.to_str().unwrap()), "{:?}", driver.jobs.all());
    assert!(wait_for(|| Registry::open(&f.state).and_then(|registry| registry.read())
        .is_ok_and(|registry| registry.jobs.is_empty())));
    driver.request("release", json!({"root": reply["result"]["root"], "folder": null}));

    let active = format!("Recorded lineage watch active for {}", side.display());
    let activations = || driver.logs.lock().unwrap().iter().filter(|line| *line == &active).count();
    assert!(wait_for(|| activations() > 0), "side's recorded watch did not start");
    let before = activations();
    git(&side, &["checkout", "-q", "-b", "side-over-zone", "zone"]);
    write(&side, "side.rs", "pub fn side_over_zone() {}\n");
    git(&side, &["add", "side.rs"]);
    git(&side, &["commit", "-q", "-m", "side over zone"]);
    assert!(wait_for(|| activations() > before), "side's recorded watch did not follow its new lineage");

    let mark = driver.jobs.all().len();
    let moved = f.move_zone();
    wait_graph(&f.state, &moved);
    assert_one_preparation(&driver.jobs, &f.state, mark, &side);
}

#[test]
fn zit_lineage_moved_while_no_server_ran_is_prepared_at_start() {
    let f = Fixture::new("recorded-lineage-moved-before-start");
    let mut driver = Driver::start(&f);
    driver.ensure_layer(&f);
    drop(driver);
    let moved = f.move_zone();
    let driver = Driver::start(&f);
    wait_graph(&f.state, &moved);
    assert_one_preparation(&driver.jobs, &f.state, 0, &f.request);
}
