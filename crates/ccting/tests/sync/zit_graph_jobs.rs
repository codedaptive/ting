// codechi:test zit
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use ::builder::{BuilderRequest, BuilderService};
use ::repo_state::GitVcs;
use ::store::location::{database_path, graph_file_path};
use ::store::registry::{GraphRecord, JobTarget, OwnLayerKey, Registry, RegistryState, RegistryStore, RetireOutcome, StoreState};
use ::store::{FileReads, LayeredStore, NodeReads, OverlayBase, Store};
use serde_json::{json, Value};

use crate::builder_process_support::{builder_log, process_options, wait_for, LIMIT};
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write, TempTree};

pub(super) struct Fixture {
    pub(super) _tree: TempTree,
    pub(super) state: PathBuf,
    pub(super) zone: PathBuf,
    pub(super) requests: [PathBuf; 2],
    pub(super) root_commit: String,
    pub(super) zone_commit: String,
}

impl Fixture {
    fn new(name: &str) -> Self {
        Self::with_files(name, &[], &[], true)
    }

    pub(super) fn with_files(name: &str, initial: &[(&str, &str)], own: &[(&str, &str)], seed: bool) -> Self {
        let tree = temp_tree(name);
        let root = tree.root.join("root");
        write(&root, "root.rs", "pub fn root_marker() {}\n");
        write(&root, "sub/hidden.rs", "pub fn hidden_marker() {}\n");
        write(&root, "skip/.gitignore", "skipped.rs\n");
        write(&root, "skip/skipped.rs", "pub fn skipped_marker() {}\n");
        for (path, body) in initial { write(&root, path, body); }
        git(&root, &["init", "-q", "-b", "main"]);
        git(&root, &["config", "ccvcslib.trunk", "main"]);
        git(&root, &["add", "."]);
        git(&root, &["add", "-f", "skip/skipped.rs"]);
        git(&root, &["commit", "-q", "-m", "root"]);
        let root_commit = git(&root, &["rev-parse", "HEAD"]);
        let zone = tree.root.join("zone");
        git(&root, &["worktree", "add", "-q", "-b", "zone", zone.to_str().unwrap()]);
        git(&root, &["config", "branch.zone.ccvcslibparent", "main"]);
        write(&zone, "zone.rs", "pub fn zone_marker() {}\n");
        for (path, body) in own { write(&zone, path, body); }
        git(&zone, &["add", "."]);
        git(&zone, &["commit", "-q", "-m", "zone"]);
        let zone_commit = git(&zone, &["rev-parse", "HEAD"]);
        let requests = [tree.root.join("request-one"), tree.root.join("request-two")];
        for (branch, path) in ["request-one", "request-two"].into_iter().zip(&requests) {
            git(&zone, &["worktree", "add", "-q", "-b", branch, path.to_str().unwrap(), "zone"]);
            git(&root, &["config", &format!("branch.{branch}.ccvcslibparent"), "zone"]);
            write(path, "request.rs", "pub fn request_marker() {}\n");
            git(path, &["add", "request.rs"]);
            git(path, &["commit", "-q", "-m", branch]);
        }
        let state = tree.root.join("state");
        if seed {
            let vcs = GitVcs::default();
            let base = Store::open_writer(&database_path(&root)).unwrap();
            let index_options = crate::support::options(&vcs);
            assert!(::index::index_repo(&root, &base, &index_options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
            let (_, built) = ::index::overlay::catch_up_overlay(
                &database_path(&zone), &|| Ok(Box::new(Store::open_reader(&database_path(&root)).unwrap())),
                &vcs, &zone, &index_options, &mut |_| {}, None,
            ).unwrap();
            assert!(built.is_some_and(|result| result.success));
            base.close().unwrap();
        }
        Self { _tree: tree, state, zone, requests, root_commit, zone_commit }
    }

    fn move_zone(&self) -> String {
        write(&self.zone, "zone.rs", "pub fn zone_after_move() {}\n");
        git(&self.zone, &["add", "zone.rs"]);
        git(&self.zone, &["commit", "-q", "-m", "move zone"]);
        git(&self.zone, &["rev-parse", "HEAD"])
    }

    fn move_trunk(&self) -> String {
        let root = self.zone.with_file_name("root");
        write(&root, "root.rs", "pub fn root_after_move() {}\n");
        git(&root, &["add", "root.rs"]);
        git(&root, &["commit", "-q", "-m", "move trunk"]);
        git(&root, &["rev-parse", "HEAD"])
    }
}

pub(super) struct Driver {
    service: BuilderService,
    messages: mpsc::Receiver<String>,
    jobs: Arc<JobLines>,
    count: Arc<AtomicUsize>,
    entered: mpsc::Receiver<usize>,
    release: Option<mpsc::Sender<()>>,
    next_id: u64,
}

impl Driver {
    pub(super) fn start(f: &Fixture, block_at: usize) -> Self {
        Self::start_with_log(f, block_at, false)
    }

    fn start_with_log(f: &Fixture, block_at: usize, file_log: bool) -> Self {
        let (send, messages) = mpsc::channel();
        let jobs = Arc::new(JobLines::default());
        let mut options = options(&f.state, send, jobs.clone());
        if file_log {
            let memory = options.job_log.clone();
            let file = process_options(&f.state).service.job_log;
            options.job_log = Arc::new(move |line| {
                file(line);
                memory(line);
            });
        }
        let service = BuilderService::start(options).unwrap();
        let (enter, entered) = mpsc::channel();
        let (release, released) = mpsc::channel();
        let released = Mutex::new(released);
        let count = Arc::new(AtomicUsize::new(0));
        let calls = count.clone();
        service.on_graph_before_publish(Arc::new(move || {
            let n = calls.fetch_add(1, Ordering::SeqCst) + 1;
            let _ = enter.send(n);
            if n == block_at {
                let _ = released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD);
            }
        }));
        Self { service, messages, jobs, count, entered, release: Some(release), next_id: 0 }
    }

    pub(super) fn request(&mut self, op: &str, fields: Value) -> Value {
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

    pub(super) fn ensure(&mut self, f: &Fixture, n: usize) {
        let reply = self.request("ensure", json!({"projectPath": f.requests[n]}));
        assert_eq!(reply["result"]["kind"], "building");
    }

    fn unblock(&mut self) {
        self.release.take().unwrap().send(()).unwrap();
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        self.release.take();
        self.service.stop(LIMIT);
    }
}

fn read(state: &Path) -> RegistryState {
    Registry::open(state).unwrap().read().unwrap()
}

fn published(state: &RegistryState, commit: &str) -> Option<GraphRecord> {
    state.graphs.iter().find(|graph| graph.commit == commit && graph.state == StoreState::Published).cloned()
}

pub(super) fn graph(state: &Path, record: &GraphRecord) -> LayeredStore {
    let below: Arc<dyn OverlayBase> = Arc::new(
        Store::open_graph_reader(state, record.parent.as_deref().unwrap(), "main").unwrap(),
    );
    LayeredStore::open_graph_reader(state, record.identity.as_deref().unwrap(), "zone", below).unwrap()
}

pub(super) fn wait_graph(state: &Path, commit: &str) -> GraphRecord {
    let found = std::cell::RefCell::new(None);
    assert!(wait_for(|| {
        *found.borrow_mut() = Registry::open(state).and_then(|registry| registry.read()).ok()
            .and_then(|registry| published(&registry, commit));
        found.borrow().is_some()
    }), "graph for {commit} did not publish");
    found.into_inner().unwrap()
}

pub(super) fn wait_layer(driver: &Driver, f: &Fixture, path: &Path) {
    assert!(driver.jobs.wait_ended_ok("open", path.to_str().unwrap()), "{:?}", driver.jobs.all());
    assert!(wait_for(|| Registry::open(&f.state).and_then(|registry| registry.read())
        .is_ok_and(|registry| registry.jobs.is_empty())));
}

#[cfg(unix)]
#[test]
fn zit_graph_file_rows_match_flat_index_for_oversize_and_symlink() {
    let f = Fixture::new("graph-oversize-symlink");
    let mut driver = Driver::start(&f, 0);
    driver.ensure(&f, 0);
    wait_layer(&driver, &f, &f.requests[0]);
    let root = f.zone.with_file_name("root");
    let large = std::fs::File::create(root.join("large.rs")).unwrap();
    large.set_len(::index::MAX_SOURCE_FILE_SIZE_BYTES + 1).unwrap();
    drop(large);
    std::os::unix::fs::symlink("root.rs", root.join("link.rs")).unwrap();
    git(&root, &["add", "large.rs", "link.rs"]);
    git(&root, &["commit", "-q", "-m", "add large file and link"]);
    let commit = git(&root, &["rev-parse", "HEAD"]);
    let graph_record = wait_graph(&f.state, &commit);
    let graph = Store::open_graph_reader(&f.state, graph_record.identity.as_deref().unwrap(), "main").unwrap();
    let flat = Store::open_writer(&f._tree.root.join("flat.db")).unwrap();
    let vcs = GitVcs::default();
    let options = crate::support::options(&vcs);
    assert!(::index::index_repo(&root, &flat, &options, &mut ::index::NoSearchSink, &mut |_| {}, None).unwrap().success);
    let large = flat.file_by_path("large.rs").unwrap().unwrap();
    assert_eq!(large.size, ::index::MAX_SOURCE_FILE_SIZE_BYTES + 1);
    assert!(large.errors.as_ref().unwrap().iter().any(|error| error.code.as_deref() == Some("size_exceeded")));
    let mut mismatches = Vec::new();
    for path in ["large.rs", "link.rs"] {
        let mut expected = flat.file_by_path(path).unwrap().unwrap();
        expected.modified_at = 0;
        expected.indexed_at = 0;
        let actual = graph.file_by_path(path).unwrap().map(|mut record| {
            record.modified_at = 0;
            record.indexed_at = 0;
            record
        });
        if actual.as_ref() != Some(&expected) {
            mismatches.push((path, expected, actual));
        }
    }
    assert!(mismatches.is_empty(), "file row mismatches: {mismatches:?}");
}

#[test]
fn zit_graph_seal_collision_discards_preparation_and_search_files() {
    use ::store::location::{preparing_graph_file_path, search_delta_path, search_index_file_path, search_index_files, sidecar_path};

    let f = Fixture::new("graph-seal-collision");
    let mut driver = Driver::start(&f, 0);
    let state = f.state.clone();
    let (entered, at_seal) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let released = Mutex::new(released);
    let first = std::sync::atomic::AtomicBool::new(true);
    driver.service.on_graph_before_seal(Arc::new(move |graph_id: i64, job_id: i64, identity: &str| {
        if first.swap(false, Ordering::SeqCst) {
            std::fs::write(graph_file_path(&state, identity), b"occupied").unwrap();
            entered.send((graph_id, job_id, identity.to_owned())).unwrap();
            released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD).unwrap();
        }
    }));
    driver.ensure(&f, 0);
    let (graph_id, job_id, identity) = at_seal.recv_timeout(EVENT_HANG_GUARD).unwrap();
    let newest_before = read(&f.state).branches;
    let preparing = preparing_graph_file_path(&f.state, graph_id);
    let search = search_index_file_path(&preparing);
    assert!(search.is_file());
    let mut files = vec![preparing.clone(), search.clone(), search_delta_path(&search)];
    files.extend(search_index_files(&search).unwrap());
    release.send(()).unwrap();
    assert!(wait_for(|| Registry::open(&f.state).and_then(|registry| registry.read())
        .is_ok_and(|registry| registry.jobs.iter().all(|job| job.job_id != job_id))));
    let publishing = read(&f.state).graphs.iter().any(|graph| graph.graph_id == graph_id && graph.state == StoreState::Publishing);
    files.extend(search_index_files(&search).unwrap());
    let mut leftovers = Vec::new();
    for file in files {
        for path in [file.clone(), sidecar_path(&file, "-wal"), sidecar_path(&file, "-shm")] {
            if path.exists() {
                leftovers.push(path);
            }
        }
    }
    assert!(!publishing && leftovers.is_empty(), "publishing={publishing}, leftovers={leftovers:?}");
    assert_eq!(std::fs::read(graph_file_path(&f.state, &identity)).unwrap(), b"occupied");
    let after = read(&f.state);
    assert!(after.graphs.iter().all(|graph| graph.graph_id != graph_id), "the lost seal's graph row is dropped");
    assert_eq!(after.branches, newest_before);
}

#[test]
fn zit_running_graph_job_holds_its_graph_until_its_own_job_discards_it() {
    let f = Fixture::new("graph-job-hold");
    let mut driver = Driver::start(&f, 0);
    let state = f.state.clone();
    let (entered, at_seal) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let released = Mutex::new(released);
    let first = std::sync::atomic::AtomicBool::new(true);
    driver.service.on_graph_before_seal(Arc::new(move |graph_id: i64, job_id: i64, identity: &str| {
        if first.swap(false, Ordering::SeqCst) {
            std::fs::write(graph_file_path(&state, identity), b"occupied").unwrap();
            entered.send((graph_id, job_id)).unwrap();
            released.lock().unwrap().recv_timeout(EVENT_HANG_GUARD).unwrap();
        }
    }));
    driver.ensure(&f, 0);
    let (graph_id, job_id) = at_seal.recv_timeout(EVENT_HANG_GUARD).unwrap();
    let registry = Registry::open(&f.state).unwrap();
    for own_job in [None, Some(job_id + 1000)] {
        assert!(matches!(registry.discard_unpublished_graph(graph_id, own_job),
            Err(::store::StoreError::HeldByJob { graph_id: held_graph, job_id: holder })
                if held_graph == graph_id && holder == job_id));
    }
    assert!(read(&f.state).graphs.iter().any(|graph| graph.graph_id == graph_id));
    release.send(()).unwrap();
    assert!(wait_for(|| Registry::open(&f.state).and_then(|registry| registry.read())
        .is_ok_and(|registry| registry.jobs.iter().all(|job| job.job_id != job_id))));
    assert!(read(&f.state).graphs.iter().all(|graph| graph.graph_id != graph_id));
}

#[test]
fn zit_graph_job_holds_its_copy_source_until_the_job_ends() {
    let f = Fixture::new("graph-job-copy-source-hold");
    let mut driver = Driver::start(&f, 0);
    driver.ensure(&f, 0);
    wait_layer(&driver, &f, &f.requests[0]);
    let old = wait_graph(&f.state, &f.zone_commit);
    let state = f.state.clone();
    let (send, outcome) = mpsc::channel();
    let first = std::sync::atomic::AtomicBool::new(true);
    driver.service.on_graph_before_seal(Arc::new(move |_: i64, job_id: i64, _: &str| {
        if first.swap(false, Ordering::SeqCst) {
            let result = Registry::open(&state).unwrap()
                .retire_store(&RegistryStore::Graph(old.graph_id), i64::MAX, 0).unwrap();
            send.send((result, job_id)).unwrap();
        }
    }));
    f.move_zone();
    let (outcome, job_id) = outcome.recv_timeout(EVENT_HANG_GUARD).unwrap();
    assert_eq!(outcome, RetireOutcome::NeededByJob);
    assert!(wait_for(|| Registry::open(&f.state).and_then(|registry| registry.read())
        .is_ok_and(|registry| registry.jobs.iter().all(|job| job.job_id != job_id))));
    assert_eq!(
        Registry::open(&f.state).unwrap().retire_store(&RegistryStore::Graph(old.graph_id), i64::MAX, 0).unwrap(),
        RetireOutcome::PinnedBy(OwnLayerKey {
            folder: f.requests[0].to_string_lossy().into_owned(),
            index_folder: ".ccting".into(),
        }),
    );
    assert!(read(&f.state).graphs.iter().any(|graph| graph.graph_id == old.graph_id));
}

#[test]
fn zit_published_graph_carries_its_own_search_index() {
    let f = Fixture::new("graph-search-index");
    let mut driver = Driver::start(&f, 0);
    driver.ensure(&f, 0);
    wait_layer(&driver, &f, &f.requests[0]);
    let root = wait_graph(&f.state, &f.root_commit);
    assert!(::store::location::search_index_file_path(&root.file).is_file());
    assert!(!root.file.with_file_name("ccting-search.db").exists());
    assert!(!f.state.join("graphs").join("ccting-search.db").exists());
    let graph = Store::open_graph_reader(&f.state, root.identity.as_deref().unwrap(), "main").unwrap();
    let mut reader = ::search::search::corpus::SearchReader::open(&root.file).unwrap().unwrap();
    let matches = reader.phrase_matches(&["root".into(), "marker".into()], false).unwrap().ids;
    let nodes = graph.nodes_by_name("root_marker").unwrap();
    assert!(nodes.iter().any(|node| matches.contains(&node.id)), "search did not find root_marker");
}

#[test]
fn zit_root_graph_search_fill_failure_still_finishes_with_the_cold_build_search() {
    let f = Fixture::new("graph-search-fill-failure");
    let mut driver = Driver::start(&f, 0);
    driver.service.on_graph_search_fill(Arc::new(|_: &Store| Err("injected search fill failure".into())));
    driver.ensure(&f, 0);
    let graph = wait_graph(&f.state, &f.root_commit);
    let store = Store::open_graph_reader(&f.state, graph.identity.as_deref().unwrap(), "main").unwrap();
    let nodes = store.nodes_by_name("root_marker").unwrap();
    assert!(nodes.iter().any(|node| node.name == "root_marker"));
    assert_eq!(store.own_completion().unwrap(), ::store::IndexCompletion::Complete);
    let search = ::search::search::corpus::SearchReader::open(&graph.file).unwrap();
    assert!(search.is_some(), "cold build search index is missing");
    let mut reader = search.unwrap();
    assert!(reader.is_current(&store).unwrap());
    let matches = reader.phrase_matches(&["root".into(), "marker".into()], false).unwrap().ids;
    assert!(nodes.iter().any(|node| matches.contains(&node.id)), "search did not find root_marker");
}

#[test]
fn zit_graph_is_published_once_and_reused_by_a_second_folder() {
    let f = Fixture::new("graph-reuse");
    let mut driver = Driver::start(&f, 0);
    driver.ensure(&f, 0);
    wait_layer(&driver, &f, &f.requests[0]);
    let root = wait_graph(&f.state, &f.root_commit);
    let identity = root.identity.as_ref().unwrap();
    assert_eq!(root.parent, None);
    assert_eq!(root.file, graph_file_path(&f.state, identity));
    assert!(root.file.is_file());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&root.file).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o400, "mode {mode:o}");
    }
    let before = driver.count.load(Ordering::SeqCst);
    let log_before = driver.jobs.all().len();
    driver.ensure(&f, 1);
    wait_layer(&driver, &f, &f.requests[1]);
    let state = read(&f.state);
    let again = published(&state, &f.root_commit).unwrap();
    assert_eq!((again.graph_id, again.identity), (root.graph_id, root.identity));
    let mut keys = HashSet::new();
    for graph in &state.graphs {
        assert!(keys.insert((&graph.repository, &graph.commit, &graph.parent, &graph.scope_digest)));
    }
    assert_eq!(driver.count.load(Ordering::SeqCst), before);
    assert!(!driver.jobs.all()[log_before..].iter().any(|line|
        line.contains(" job start prepare-graph ") || line.contains(" job start build-root-graph ")));
    assert!(state.jobs.is_empty());
}

#[test]
fn zit_layer_waits_for_an_unpublished_graph_then_finishes_without_another_call() {
    let f = Fixture::new("graph-wait");
    let mut driver = Driver::start(&f, 1);
    driver.ensure(&f, 0);
    assert_eq!(driver.entered.recv_timeout(EVENT_HANG_GUARD).unwrap(), 1);
    let state = read(&f.state);
    assert!(state.graphs.iter().any(|graph| graph.commit == f.root_commit && graph.state != StoreState::Published));
    assert!(state.jobs.iter().any(|job| matches!(&job.target, JobTarget::Branch { commit, .. } if commit == &f.root_commit)));
    let answer = driver.request("layerState", json!({"root": f.requests[0], "ask": false}));
    assert_eq!(answer["result"]["state"], "queued", "{answer}");
    assert!(!driver.jobs.ended_ok("open", f.requests[0].to_str().unwrap()));
    driver.unblock();
    wait_graph(&f.state, &f.root_commit);
    wait_layer(&driver, &f, &f.requests[0]);
    assert!(read(&f.state).jobs.is_empty());
}

#[test]
fn zit_builder_log_records_only_the_call_that_waited_for_a_graph() {
    let f = Fixture::new("graph-call-wait-log");
    let root = f.zone.with_file_name("root");
    for branch in ["request-one", "request-two"] {
        git(&root, &["config", &format!("branch.{branch}.ccvcslibparent"), "main"]);
    }
    let mut driver = Driver::start_with_log(&f, 1, true);
    driver.ensure(&f, 0);
    assert_eq!(driver.entered.recv_timeout(EVENT_HANG_GUARD).unwrap(), 1);
    let answer = driver.request("layerState", json!({"root": f.requests[0], "ask": false}));
    assert_eq!(answer["result"]["state"], "queued", "{answer}");
    driver.unblock();
    wait_layer(&driver, &f, &f.requests[0]);
    driver.ensure(&f, 1);
    wait_layer(&driver, &f, &f.requests[1]);
    driver.service.stop(LIMIT);

    let lines = builder_log(&f.state);
    let waits: Vec<_> = lines.iter().filter(|line| line.starts_with("call-wait ")).collect();
    assert_eq!(waits.len(), 1, "{lines:?}");
    let fields: Vec<_> = waits[0].split_once("call-wait ").unwrap().1.split_whitespace().collect();
    assert_eq!(fields.len(), 5, "{:?}", waits[0]);
    assert_eq!(fields[0], "call=-");
    assert_eq!(fields[1], format!("folder={}", f.requests[0].display()));
    assert_eq!(fields[2], "cause=graph-queued");
    assert!(fields[3].strip_prefix("job=").is_some_and(|id| !id.is_empty()));
    assert!(fields[4].strip_prefix("waited_ms=").is_some_and(|ms| ms.parse::<u64>().is_ok()));
}

#[test]
fn zit_branch_move_publishes_beside_the_old_graph_without_folder_jobs() {
    let f = Fixture::new("graph-branch-move");
    let mut driver = Driver::start(&f, 0);
    for n in 0..2 {
        driver.ensure(&f, n);
        wait_layer(&driver, &f, &f.requests[n]);
    }
    let old = wait_graph(&f.state, &f.zone_commit);
    let old_id = old.identity.as_ref().unwrap().clone();
    let before = driver.jobs.all().len();
    let new_commit = f.move_zone();
    let new = wait_graph(&f.state, &new_commit);
    let new_id = new.identity.as_ref().unwrap();
    assert_ne!(&old_id, new_id);
    assert!(graph_file_path(&f.state, &old_id).is_file());
    assert!(graph_file_path(&f.state, new_id).is_file());
    assert!(wait_for(|| {
        let state = read(&f.state);
        published(&state, &f.zone_commit).is_some_and(|graph| graph.identity.as_deref() == Some(old_id.as_str()))
            && state.branches.iter().any(|branch| branch.repository == new.repository && branch.branch == "zone"
                && branch.parent == new.parent && branch.scope_digest == new.scope_digest && branch.identity == *new_id)
            && state.jobs.is_empty()
    }));
    for path in &f.requests {
        let place = driver.request("queuePlace", json!({"root": path, "ask": false}));
        assert_eq!(place["result"]["place"], "notQueued", "{place}");
        assert!(!driver.jobs.all()[before..].iter().any(|line| line.contains(" job start ") && line.ends_with(path.to_str().unwrap())));
    }
}

#[test]
fn zit_zone_graph_drops_a_path_a_nested_gitignore_added_by_the_move_excludes() {
    let f = Fixture::new("graph-nested-gitignore-move");
    let mut driver = Driver::start(&f, 0);
    for n in 0..2 {
        driver.ensure(&f, n);
        wait_layer(&driver, &f, &f.requests[n]);
    }
    wait_graph(&f.state, &f.zone_commit);
    let root = wait_graph(&f.state, &f.root_commit);
    let parent = Store::open_graph_reader(&f.state, root.identity.as_deref().unwrap(), "main").unwrap();
    assert!(parent.nodes_by_file("sub/hidden.rs").unwrap().iter().any(|node| node.name == "hidden_marker"));
    write(&f.zone, "sub/.gitignore", "hidden.rs\n");
    git(&f.zone, &["add", "sub/.gitignore"]);
    git(&f.zone, &["commit", "-q", "-m", "exclude hidden"]);
    let moved = git(&f.zone, &["rev-parse", "HEAD"]);
    let zone = wait_graph(&f.state, &moved);
    let graph = graph(&f.state, &zone);
    let has = |path: &str, name: &str| graph.nodes_by_file(path).unwrap().iter().any(|node| node.name == name);
    assert!(!has("sub/hidden.rs", "hidden_marker"));
    assert!(has("root.rs", "root_marker"));
    assert!(has("zone.rs", "zone_marker"));
}

#[test]
fn zit_zone_graph_leaves_out_a_changed_path_a_nested_gitignore_at_the_parent_already_excludes() {
    let f = Fixture::new("graph-parent-nested-gitignore");
    let mut driver = Driver::start(&f, 0);
    for n in 0..2 {
        driver.ensure(&f, n);
        wait_layer(&driver, &f, &f.requests[n]);
    }
    wait_graph(&f.state, &f.zone_commit);
    write(&f.zone, "skip/skipped.rs", "pub fn skipped_after_move() {}\n");
    git(&f.zone, &["add", "skip/skipped.rs"]);
    git(&f.zone, &["commit", "-q", "-m", "change excluded file"]);
    let moved = git(&f.zone, &["rev-parse", "HEAD"]);
    let zone = wait_graph(&f.state, &moved);
    let graph = graph(&f.state, &zone);
    let has = |path: &str, name: &str| graph.nodes_by_file(path).unwrap().iter().any(|node| node.name == name);
    assert!(!has("skip/skipped.rs", "skipped_marker"));
    assert!(!has("skip/skipped.rs", "skipped_after_move"));
    assert!(has("zone.rs", "zone_marker"));
}

#[test]
fn zit_root_graph_drops_a_path_a_nested_gitignore_added_on_trunk_excludes() {
    let f = Fixture::new("graph-trunk-nested-gitignore");
    let mut driver = Driver::start(&f, 0);
    for n in 0..2 {
        driver.ensure(&f, n);
        wait_layer(&driver, &f, &f.requests[n]);
    }
    let root = wait_graph(&f.state, &f.root_commit);
    let old = Store::open_graph_reader(&f.state, root.identity.as_deref().unwrap(), "main").unwrap();
    assert!(old.nodes_by_file("sub/hidden.rs").unwrap().iter().any(|node| node.name == "hidden_marker"));
    let trunk = f.zone.with_file_name("root");
    write(&trunk, "sub/.gitignore", "hidden.rs\n");
    git(&trunk, &["add", "sub/.gitignore"]);
    git(&trunk, &["commit", "-q", "-m", "exclude hidden on trunk"]);
    let moved = git(&trunk, &["rev-parse", "HEAD"]);
    let root = wait_graph(&f.state, &moved);
    let graph = Store::open_graph_reader(&f.state, root.identity.as_deref().unwrap(), "main").unwrap();
    let has = |path: &str, name: &str| graph.nodes_by_file(path).unwrap().iter().any(|node| node.name == name);
    assert!(!has("sub/hidden.rs", "hidden_marker"));
    assert!(has("root.rs", "root_marker"));
}

#[test]
fn zit_zone_graph_hides_a_parent_path_the_zone_deletes() {
    let f = Fixture::new("graph-zone-deletes-parent-path");
    let mut driver = Driver::start(&f, 0);
    for n in 0..2 {
        driver.ensure(&f, n);
        wait_layer(&driver, &f, &f.requests[n]);
    }
    wait_graph(&f.state, &f.zone_commit);
    git(&f.zone, &["rm", "-q", "root.rs"]);
    git(&f.zone, &["commit", "-q", "-m", "delete parent path"]);
    let moved = git(&f.zone, &["rev-parse", "HEAD"]);
    let zone = wait_graph(&f.state, &moved);
    let graph = graph(&f.state, &zone);
    let has = |path: &str, name: &str| graph.nodes_by_file(path).unwrap().iter().any(|node| node.name == name);
    assert!(!has("root.rs", "root_marker"));
    assert!(has("zone.rs", "zone_marker"));
}

#[test]
fn zit_graph_whose_branch_moved_before_publication_is_kept_without_pointer() {
    let f = Fixture::new("graph-moved-before-publication");
    let mut driver = Driver::start(&f, 2);
    driver.ensure(&f, 0);
    assert_eq!(driver.entered.recv_timeout(EVENT_HANG_GUARD).unwrap(), 1);
    assert_eq!(driver.entered.recv_timeout(EVENT_HANG_GUARD).unwrap(), 2);
    let state = read(&f.state);
    let preparing = state.graphs.iter().find(|graph| graph.commit == f.zone_commit).unwrap();
    assert_eq!(preparing.state, StoreState::Publishing);
    let identity = preparing.identity.as_ref().unwrap().clone();
    let moved = f.move_zone();
    assert_ne!(moved, f.zone_commit);
    driver.unblock();
    let graph = wait_graph(&f.state, &f.zone_commit);
    assert_eq!(graph.identity.as_deref(), Some(identity.as_str()));
    assert!(graph_file_path(&f.state, &identity).is_file());
    assert!(!read(&f.state).branches.iter().any(|branch| branch.repository == graph.repository
        && branch.branch == "zone" && branch.identity == identity));
}

#[test]
fn zit_zone_graph_over_a_moved_trunk_leaves_out_a_changed_path_a_nested_gitignore_excludes() {
    let f = Fixture::new("graph-moved-trunk-nested-gitignore");
    let mut driver = Driver::start(&f, 0);
    for n in 0..2 {
        driver.ensure(&f, n);
        wait_layer(&driver, &f, &f.requests[n]);
    }
    wait_graph(&f.state, &f.zone_commit);
    let trunk = f.zone.with_file_name("root");
    write(&trunk, "skip/skipped.rs", "pub fn skipped_on_trunk() {}\n");
    write(&trunk, "root.rs", "pub fn root_after_move() {}\n");
    git(&trunk, &["add", "skip/skipped.rs", "root.rs"]);
    git(&trunk, &["commit", "-q", "-m", "move trunk"]);
    let trunk_commit = git(&trunk, &["rev-parse", "HEAD"]);
    git(&f.zone, &["rebase", "-q", "main"]);
    let moved = git(&f.zone, &["rev-parse", "HEAD"]);
    let zone = wait_graph(&f.state, &moved);
    let root = wait_graph(&f.state, &trunk_commit);
    let below: Arc<dyn OverlayBase> = Arc::new(Store::open_graph_reader(&f.state, root.identity.as_deref().unwrap(), "main").unwrap());
    assert!(below.nodes_by_file("root.rs").unwrap().iter().any(|node| node.name == "root_after_move"));
    let graph = LayeredStore::open_graph_reader(&f.state, zone.identity.as_deref().unwrap(), "zone", below).unwrap();
    let has = |path: &str, name: &str| graph.nodes_by_file(path).unwrap().iter().any(|node| node.name == name);
    assert!(!has("skip/skipped.rs", "skipped_marker"));
    assert!(!has("skip/skipped.rs", "skipped_on_trunk"));
    assert!(has("zone.rs", "zone_marker"));
}

#[test]
fn zit_zone_graph_whose_trunk_moved_under_it_answers_over_the_new_trunk_graph() {
    let f = Fixture::new("graph-parent-moved");
    let mut driver = Driver::start(&f, 0);
    for n in 0..2 {
        driver.ensure(&f, n);
        wait_layer(&driver, &f, &f.requests[n]);
    }
    let old = wait_graph(&f.state, &f.zone_commit);
    let trunk = f.move_trunk();
    git(&f.zone, &["rebase", "-q", "main"]);
    let moved = git(&f.zone, &["rev-parse", "HEAD"]);
    let zone = wait_graph(&f.state, &moved);
    let root = wait_graph(&f.state, &trunk);
    assert_ne!(zone.identity, old.identity);
    assert_eq!(zone.parent, root.identity);
    let below: Arc<dyn OverlayBase> = Arc::new(Store::open_graph_reader(&f.state, root.identity.as_deref().unwrap(), "main").unwrap());
    let graph = LayeredStore::open_graph_reader(&f.state, zone.identity.as_deref().unwrap(), "zone", below).unwrap();
    let has = |path: &str, name: &str| graph.nodes_by_file(path).unwrap().iter().any(|node| node.name == name);
    assert!(has("root.rs", "root_after_move") && !has("root.rs", "root_marker"));
    assert!(has("zone.rs", "zone_marker") && !has("request.rs", "request_marker"));
}

#[test]
fn zit_root_graph_search_fill_runs_before_the_finish() {
    let f = Fixture::new("graph-root-search-before-finish");
    let mut driver = Driver::start(&f, 0);
    let (observed, completions) = mpsc::channel();
    driver.service.on_graph_search_fill(Arc::new(move |store: &Store| {
        let completion = store.own_completion().map_err(|error| error.to_string())?;
        observed.send((store.path().to_path_buf(), store.is_layered(), completion)).map_err(|error| error.to_string())?;
        Ok(())
    }));
    driver.ensure(&f, 0);
    wait_layer(&driver, &f, &f.requests[0]);
    let completions: Vec<_> = completions.try_iter().filter(|(_, layered, _)| !*layered).collect();
    assert!(!completions.is_empty(), "search fill hook was not called on a root graph");
    let failed: Vec<_> = completions.into_iter()
        .filter_map(|(path, _, completion)| (completion == ::store::IndexCompletion::Complete).then_some(path))
        .collect();
    assert!(failed.is_empty(), "search filled after finish: {failed:?}");
}

#[test]
fn zit_pinned_branch_without_newest_moves_and_queues_one_preparation_with_pins_unchanged() {
    let f = Fixture::new("pinned-branch-without-newest-moves");
    let mut driver = Driver::start(&f, 2);
    driver.ensure(&f, 0);
    assert_eq!(driver.entered.recv_timeout(EVENT_HANG_GUARD).unwrap(), 1);
    assert_eq!(driver.entered.recv_timeout(EVENT_HANG_GUARD).unwrap(), 2);
    let moved = f.move_zone();
    assert_ne!(moved, f.zone_commit);
    driver.unblock();
    let old = wait_graph(&f.state, &f.zone_commit);
    let old_id = old.identity.as_ref().unwrap().clone();
    assert!(!read(&f.state).branches.iter().any(|branch| branch.repository == old.repository && branch.branch == "zone"));
    wait_layer(&driver, &f, &f.requests[0]);
    let layer_snapshot = || {
        let state = read(&f.state);
        let layer = state.own_layers.iter().find(|layer| layer.key.folder == f.requests[0].to_str().unwrap()).unwrap();
        let generation = layer.current_generation.unwrap();
        let pins = layer.generations.iter().find(|record| record.generation == generation).unwrap().pins.clone();
        (generation, pins)
    };
    let before_layer = layer_snapshot();
    assert!(before_layer.1.contains(&old_id));
    let before_jobs = driver.jobs.all().len();
    write(&f.zone, "zone.rs", "pub fn zone_after_second_move() {}\n");
    git(&f.zone, &["add", "zone.rs"]);
    git(&f.zone, &["commit", "-q", "-m", "move zone again"]);
    let new_commit = git(&f.zone, &["rev-parse", "HEAD"]);
    let new = wait_graph(&f.state, &new_commit);
    let new_id = new.identity.as_ref().unwrap();
    assert_ne!(&old_id, new_id);
    assert!(wait_for(|| {
        let state = read(&f.state);
        state.branches.iter().any(|branch| branch.repository == new.repository && branch.branch == "zone"
            && branch.identity == *new_id) && state.jobs.is_empty()
    }));
    assert!(driver.jobs.wait_for(|lines| lines[before_jobs..].iter().any(|line| line.contains(" job end prepare-graph "))));
    assert!(graph_file_path(&f.state, &old_id).is_file());
    assert_eq!(layer_snapshot(), before_layer);
    let lines = driver.jobs.all();
    let after = &lines[before_jobs..];
    assert_eq!(after.iter().filter(|line| line.contains(" job start prepare-graph ")).count(), 1, "{after:?}");
    for path in &f.requests {
        assert!(!after.iter().any(|line| line.ends_with(path.to_str().unwrap())), "{after:?}");
    }
}
