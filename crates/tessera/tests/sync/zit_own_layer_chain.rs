// codechi:test zit
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::Duration;

use ::builder::{BuilderRequest, BuilderService, EnsureOutcome, LayerState as BuildState};
use ::builder_process::BuilderClient;
use ::search::search::corpus::SearchReader;
use ::store::identity::RecordedIdentity;
use ::store::layer_file::LayerFileReads;
use ::store::location::{database_path, search_index_file_path};
use ::store::registry::{GraphRecord, Registry, StoreState};
use ::store::{LayerOrigin, LayerState, NodeReads, StateRead, Store};

use crate::builder_process_support::{builder_log, client_options, force_kill, wait_for, BUILDER_NO_WATCH, LIMIT};
use crate::builder_service_support::{options, JobLines, EVENT_HANG_GUARD};
use crate::support::{git, temp_tree, write, TempTree};
use crate::test_client::TestClient;

const BRANCHES: [&str; 4] = ["main", "zone", "feature", "request"];
const MARKERS: [&str; 4] = ["mainmarker", "zonemarker", "featuremarker", "requestmarker"];

struct Chain {
    _tree: TempTree,
    state: PathBuf,
    levels: Vec<PathBuf>,
    commits: Vec<String>,
    leaf: PathBuf,
}

impl Chain {
    fn new(sparse: bool) -> Self {
        let tree = temp_tree("own-layer-chain");
        let main = tree.root.join("main");
        write(&main, "inside/main.rs", "pub fn mainmarker() {}\n");
        write(&main, "outside/omitted.rs", "pub fn outside_marker() {}\n");
        git(&main, &["init", "-q", "-b", "main"]);
        git(&main, &["config", "ccvcslib.trunk", "main"]);
        git(&main, &["add", "."]);
        git(&main, &["commit", "-q", "-m", "main"]);
        let mut levels = vec![main];
        let mut commits = vec![git(&levels[0], &["rev-parse", "HEAD"])];
        for n in 1..4 {
            let folder = tree.root.join(BRANCHES[n]);
            git(&levels[n - 1], &["worktree", "add", "-q", "-b", BRANCHES[n], folder.to_str().unwrap(), BRANCHES[n - 1]]);
            git(&levels[0], &["config", &format!("branch.{}.ccvcslibparent", BRANCHES[n]), BRANCHES[n - 1]]);
            let file = format!("inside/{}.rs", BRANCHES[n]);
            write(&folder, &file, &format!("pub fn {}() {{}}\n", MARKERS[n]));
            git(&folder, &["add", &file]);
            git(&folder, &["commit", "-q", "-m", BRANCHES[n]]);
            commits.push(git(&folder, &["rev-parse", "HEAD"]));
            levels.push(folder);
        }
        let leaf = tree.root.join("leaf");
        git(&levels[3], &["worktree", "add", "-q", "-b", "leaf", leaf.to_str().unwrap(), "request"]);
        git(&levels[0], &["config", "branch.leaf.ccvcslibparent", "request"]);
        write(&leaf, "inside/leaf.rs", "pub fn leafmarker() {}\n");
        git(&leaf, &["add", "inside/leaf.rs"]);
        git(&leaf, &["commit", "-q", "-m", "leaf"]);
        if sparse {
            for folder in levels.iter().chain([&leaf]) {
                git(folder, &["sparse-checkout", "set", "--cone", "inside"]);
                assert!(!folder.join("outside/omitted.rs").exists());
            }
        }
        let state = tree.root.join("state");
        Self { _tree: tree, state, levels, commits, leaf }
    }

    fn client(&self) -> TestClient {
        let mut options = client_options(&self.state, Duration::from_secs(20));
        options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
        TestClient::start(options)
    }

    fn ensure(&self, client: &BuilderClient, folder: &Path, revision: &str, plain: bool) {
        let root = folder.to_str().unwrap();
        client.ensure(root, None);
        assert!(wait_for(|| {
            if !plain && !matches!(client.layer_state_in(root, None, false), Ok(Some(BuildState::Built))) {
                return false;
            }
            states(&self.state, folder, plain).first().is_some_and(|state| state.recorded_revision.as_deref() == Some(revision))
        }), "{root} did not build at {revision}: {:?}", builder_log(&self.state));
    }

    fn graph(&self, n: usize) -> GraphRecord {
        Registry::open(&self.state).unwrap().read().unwrap().graphs.into_iter()
            .find(|graph| graph.commit == self.commits[n] && graph.state == StoreState::Published)
            .unwrap_or_else(|| panic!("no published graph for {}", BRANCHES[n]))
    }
}

fn states(state: &Path, folder: &Path, plain: bool) -> Vec<LayerState> {
    let read = if plain {
        Store::open_reader(&database_path(folder)).and_then(|store| store.read_one_state(|_| Ok(())))
    } else {
        match ::builder::open_own_layer(state, folder, None) {
            Some(Ok(view)) => view.read_one_state(|_| Ok(())),
            _ => return Vec::new(),
        }
    };
    match read {
        Ok(StateRead::Read { states, .. }) => states,
        _ => Vec::new(),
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

fn chain_case(sparse: bool, level: usize) {
    let chain = Chain::new(sparse);
    let guard = chain.client();
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    chain.ensure(client, &chain.levels[level], &chain.commits[level], level == 0);
    let leaf_head = git(&chain.leaf, &["rev-parse", "HEAD"]);
    chain.ensure(client, &chain.leaf, &leaf_head, false);

    let view = ::builder::open_layer_base(&chain.state, &chain.levels[level], None).unwrap();
    if sparse {
        assert!(!chain.levels[level].join("outside/omitted.rs").exists());
        let nodes = view.nodes_by_file("outside/omitted.rs").unwrap();
        assert!(nodes.iter().any(|node| node.name == "outside_marker"));
    }
    let states = states(&chain.state, &chain.levels[level], level == 0);
    assert_eq!(states.len(), level + 1);
    if level == 0 {
        assert_eq!(states[0].origin, None);
    } else {
        assert!(matches!(&states[0].origin, Some(LayerOrigin::Own { .. })));
        for (state, n) in states[1..].iter().zip((0..level).rev()) {
            assert_eq!(state.origin, Some(LayerOrigin::Graph {
                branch: BRANCHES[n].into(), identity: chain.graph(n).identity.unwrap(),
            }));
        }
    }

    let graph = chain.graph(level);
    let search_file = search_index_file_path(&graph.file);
    assert!(search_file.is_file(), "{}", search_file.display());
    let mut reader = SearchReader::open(&graph.file).unwrap().unwrap();
    let matches = reader.phrase_matches(&[MARKERS[level].into()], false).unwrap().ids;
    let nodes = view.nodes_by_name(MARKERS[level]).unwrap();
    assert!(nodes.iter().any(|node| matches.contains(&node.id)), "search did not find {}", MARKERS[level]);
}

#[test]
fn zit_own_layer_chain_states_and_graph_search() {
    let mut failed = Vec::new();
    for (sparse, level, name) in [
        (false, 0, "plain main"), (false, 1, "plain zone"),
        (false, 2, "plain feature"), (false, 3, "plain request"),
        (true, 0, "sparse main"), (true, 1, "sparse zone"),
        (true, 2, "sparse feature"), (true, 3, "sparse request"),
    ] {
        if std::panic::catch_unwind(|| chain_case(sparse, level)).is_err() {
            eprintln!("FAIL: {name}");
            failed.push(name);
        } else {
            eprintln!("PASS: {name}");
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[test]
fn zit_shared_graph_uses_each_childs_step_branch() {
    let chain = Chain::new(false);
    let zone2 = chain._tree.root.join("zone2");
    let feature2 = chain._tree.root.join("feature2");
    let main = &chain.levels[0];
    git(main, &["worktree", "add", "-q", "-b", "zone2", zone2.to_str().unwrap(), "zone"]);
    git(main, &["config", "branch.zone2.ccvcslibparent", "main"]);
    git(&zone2, &["worktree", "add", "-q", "-b", "feature2", feature2.to_str().unwrap(), "zone2"]);
    git(main, &["config", "branch.feature2.ccvcslibparent", "zone2"]);
    write(&feature2, "inside/feature2.rs", "pub fn feature2marker() {}\n");
    git(&feature2, &["add", "inside/feature2.rs"]);
    git(&feature2, &["commit", "-q", "-m", "feature2"]);
    let feature2_head = git(&feature2, &["rev-parse", "HEAD"]);

    let guard = chain.client();
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    chain.ensure(client, &chain.levels[2], &chain.commits[2], false);
    let identity = chain.graph(1).identity.unwrap();
    chain.ensure(client, &feature2, &feature2_head, false);

    let registry = Registry::open(&chain.state).unwrap().read().unwrap();
    let graphs: Vec<_> = registry.graphs.iter().filter(|graph|
        graph.commit == chain.commits[1] && graph.state == StoreState::Published
    ).collect();
    assert_eq!(graphs.len(), 1);
    assert_eq!(graphs[0].identity.as_deref(), Some(identity.as_str()));
    for (folder, branch) in [(&chain.levels[2], "zone"), (&feature2, "zone2")] {
        assert_eq!(states(&chain.state, folder, false)[1].origin, Some(LayerOrigin::Graph {
            branch: branch.into(), identity: identity.clone(),
        }));
    }
}

#[test]
fn zit_own_layer_rebuilds_when_sparse_cone_changes() {
    let chain = Chain::new(true);
    let folder = &chain.levels[3];
    let root = folder.to_str().unwrap();
    write(folder, "inside/zone.rs", "pub fn dirtyzone() {}\n");
    let guard = chain.client();
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    chain.ensure(client, folder, &chain.commits[3], false);
    assert!(wait_for(|| matches!(client.ensure(root, None), EnsureOutcome::Ready { .. })));
    let view = ::builder::open_own_layer(&chain.state, folder, None).unwrap().unwrap();
    let nodes = view.nodes_by_file("inside/zone.rs").unwrap();
    assert!(nodes.iter().any(|node| node.name == "dirtyzone"));
    drop(view);

    git(folder, &["sparse-checkout", "set", "--cone", "outside"]);
    assert!(wait_for(|| {
        let ready = matches!(client.ensure(root, None), EnsureOutcome::Ready { .. });
        let built = matches!(client.layer_state_in(root, None, false), Ok(Some(BuildState::Built)));
        ready && built
    }), "sparse cone change did not build a ready own layer: {:?}", builder_log(&chain.state));
    let view = ::builder::open_own_layer(&chain.state, folder, None).unwrap().unwrap();
    let nodes = view.nodes_by_file("inside/zone.rs").unwrap();
    assert!(nodes.iter().any(|node| node.name == "zonemarker"));
    assert!(!nodes.iter().any(|node| node.name == "dirtyzone"));
}

struct GenerationService {
    service: BuilderService,
    messages: Receiver<String>,
    jobs: Arc<JobLines>,
    next_id: u64,
}

impl GenerationService {
    fn start(state: &Path) -> Self {
        let (send, messages) = mpsc::channel();
        let jobs = Arc::new(JobLines::default());
        let mut opts = options(state, send, jobs.clone());
        let watch_options = opts.watch_options.clone();
        opts.watch_options = Arc::new(move || {
            let mut options = watch_options();
            options.watch.probe.env.get_or_insert_with(Default::default)
                .insert("CCTING_NO_WATCH".into(), "1".into());
            options
        });
        let service = BuilderService::start(opts).unwrap();
        Self { service, messages, jobs, next_id: 0 }
    }

    fn request(&mut self, op: &str, fields: serde_json::Value) -> serde_json::Value {
        self.next_id += 1;
        let mut request = serde_json::json!({"id": self.next_id, "op": op});
        request.as_object_mut().unwrap().extend(fields.as_object().unwrap().clone());
        self.service.handle(serde_json::from_value::<BuilderRequest>(request).unwrap());
        loop {
            let reply: serde_json::Value = serde_json::from_str(&self.messages.recv_timeout(EVENT_HANG_GUARD).unwrap()).unwrap();
            if reply["id"] == self.next_id {
                return reply;
            }
        }
    }
}

impl Drop for GenerationService {
    fn drop(&mut self) {
        self.service.stop(LIMIT);
    }
}

#[test]
fn zit_own_generation_sync_after_publish_uses_the_current_generation() {
    let chain = Chain::new(false);
    let folder = &chain.levels[1];
    let root = folder.to_str().unwrap();
    let mut driver = GenerationService::start(&chain.state);
    let first = driver.request("ensure", serde_json::json!({"projectPath": root}));
    assert_eq!(first["ok"], true, "{first}");
    let driver_cell = std::cell::RefCell::new(&mut driver);
    assert!(wait_for(|| {
        let answer = driver_cell.borrow_mut().request("ensure", serde_json::json!({"projectPath": root}));
        answer["result"]["kind"] == "ready"
    }));
    drop(driver_cell);
    let caught_up = driver.request("caughtUp", serde_json::json!({"root": root}));
    assert_eq!(caught_up["ok"], true, "{caught_up}");
    let held = ::builder::open_own_layer(&chain.state, folder, None).unwrap().unwrap();
    let old_identity = held.layer_identity().unwrap().recorded.unwrap();
    let old_record = Registry::open(&chain.state).unwrap().read().unwrap().own_layers.into_iter()
        .find(|layer| layer.key.folder == root).unwrap();
    let old = old_record.current_generation.unwrap();
    let old_pins = old_record.generations.iter().find(|generation| generation.generation == old).unwrap().pins.clone();
    write(&chain.levels[0], "inside/main.rs", "pub fn movedmainmarker() {}\n");
    git(&chain.levels[0], &["add", "inside/main.rs"]);
    git(&chain.levels[0], &["commit", "-q", "-m", "move main"]);
    git(folder, &["rebase", "-q", "main"]);
    driver.service.prepare_own_generation_beside_held(folder, None).unwrap();
    let after = Registry::open(&chain.state).unwrap().read().unwrap().own_layers.into_iter()
        .find(|layer| layer.key.folder == root).unwrap();
    let current = after.current_generation.unwrap();
    let published = after.generations.iter().find(|generation| generation.generation == current).unwrap();
    assert_ne!(current, old);
    assert_eq!(published.state, StoreState::Published);
    assert_ne!(published.pins, old_pins);
    write(folder, "inside/zone.rs", "pub fn heldsyncmarker() {}\n");
    let sync = driver.request("sync", serde_json::json!({"root": root}));
    assert_eq!(sync["ok"], true, "{sync}");
    assert_eq!(sync["result"]["sync"]["success"], true, "{sync}");
    assert_eq!(held.layer_identity().unwrap().recorded, Some(old_identity));
    assert!(!held.nodes_by_name("heldsyncmarker").unwrap().iter().any(|node| node.name == "heldsyncmarker"));
    let now = ::builder::open_own_layer(&chain.state, folder, None).unwrap().unwrap();
    assert!(now.nodes_by_name("heldsyncmarker").unwrap().iter().any(|node| node.name == "heldsyncmarker"));
}

#[test]
fn zit_stopped_own_generation_resumes_with_the_same_number() {
    let chain = Chain::new(false);
    let folder = &chain.levels[1];
    let root = folder.to_str().unwrap();
    let mut driver = GenerationService::start(&chain.state);
    let (stopped, numbers) = mpsc::channel();
    let once = AtomicBool::new(false);
    driver.service.on_own_generation_build(Arc::new(move |number| {
        if !once.swap(true, Ordering::SeqCst) {
            stopped.send(number).unwrap();
            true
        } else {
            false
        }
    }));
    let first = driver.request("ensure", serde_json::json!({"projectPath": root}));
    assert_eq!(first["result"]["kind"], "building", "{first}");
    let number = numbers.recv_timeout(EVENT_HANG_GUARD).unwrap();
    assert!(driver.jobs.wait_for(|lines| lines.iter().any(|line|
        line.contains(&format!(" job end open {root} failed:")))), "{:?}", driver.jobs.all());
    let before = Registry::open(&chain.state).unwrap().read().unwrap().own_layers.into_iter()
        .find(|layer| layer.key.folder == root).unwrap();
    let preparing = before.generations.iter().find(|generation| generation.generation == number).unwrap();
    assert_eq!(preparing.state, StoreState::Preparing);
    let pins = preparing.pins.clone();
    let retry = driver.request("ensure", serde_json::json!({"projectPath": root}));
    assert_eq!(retry["result"]["kind"], "building", "{retry}");
    assert!(wait_for(|| Registry::open(&chain.state).and_then(|registry| registry.read()).is_ok_and(|registry|
        registry.own_layers.iter().any(|layer| layer.key.folder == root && layer.current_generation == Some(number)
            && layer.generations.iter().any(|generation| generation.generation == number && generation.state == StoreState::Published)))));
    let after = Registry::open(&chain.state).unwrap().read().unwrap().own_layers.into_iter()
        .find(|layer| layer.key.folder == root).unwrap();
    let published = after.generations.iter().find(|generation| generation.generation == number).unwrap();
    assert_eq!(published.pins, pins);
    assert_eq!(published.file.file_name().unwrap().to_str().unwrap(), format!("ccting-own-{number}.db"));
    assert!(published.file.is_file());
}

#[test]
fn zit_own_generation_changes_on_branch_switch_with_equal_pins() {
    let chain = Chain::new(false);
    let guard = chain.client();
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    let folder = &chain.leaf;
    let root = folder.to_str().unwrap();
    let head = git(folder, &["rev-parse", "HEAD"]);
    chain.ensure(client, folder, &head, false);
    assert!(wait_for(|| matches!(client.ensure(root, None), EnsureOutcome::Ready { .. })));
    let record = || Registry::open(&chain.state).unwrap().read().unwrap().own_layers.into_iter()
        .find(|layer| layer.key.folder == root).unwrap();
    let before = record();
    let old = before.current_generation.unwrap();
    let pins = before.generations.iter().find(|generation| generation.generation == old).unwrap().pins.clone();
    client.release(root);
    git(folder, &["checkout", "-q", "-b", "alternate-leaf"]);
    git(&chain.levels[0], &["config", "branch.alternate-leaf.ccvcslibparent", "request"]);
    client.ensure(root, None);
    assert!(wait_for(|| record().current_generation.is_some_and(|generation| generation != old)),
        "branch switch did not publish a new generation: {:?}", builder_log(&chain.state));
    let after = record();
    let new = after.current_generation.unwrap();
    let generation = after.generations.iter().find(|generation| generation.generation == new).unwrap();
    assert_eq!(generation.pins, pins);
    assert_ne!(new, old);
    assert_eq!(generation.file.file_name().unwrap().to_str().unwrap(), format!("ccting-own-{new}.db"));
}

#[test]
fn zit_own_generation_no_row_sync_records_current_inputs_without_a_write() {
    let chain = Chain::new(false);
    let guard = chain.client();
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    let folder = &chain.leaf;
    let root = folder.to_str().unwrap();
    let head = git(folder, &["rev-parse", "HEAD"]);
    chain.ensure(client, folder, &head, false);
    assert!(wait_for(|| matches!(client.ensure(root, None), EnsureOutcome::Ready { .. })));
    client.caught_up(root);
    let before = states(&chain.state, folder, false).remove(0);
    write(folder, ".gitignore", "ignored-by-the-test/\n");
    git(folder, &["add", ".gitignore"]);
    git(folder, &["commit", "-q", "-m", "scope change"]);
    let head = git(folder, &["rev-parse", "HEAD"]);
    let expected_scope = ::repo_state::scope_digest(&::repo_state::GitVcs::default(), folder);
    let result = client.sync_result(root).unwrap();
    assert!(result.success);
    assert!(result.added.is_empty() && result.modified.is_empty() && result.removed.is_empty(), "{result:?}");
    let after = states(&chain.state, folder, false).remove(0);
    assert_eq!(after.writes, before.writes);
    assert_eq!(after.completion, before.completion);
    assert_eq!(after.recorded_revision.as_deref(), Some(head.as_str()));
    let view = ::builder::open_own_layer(&chain.state, folder, None).unwrap().unwrap();
    let Some(RecordedIdentity::Own { inputs, .. }) = view.layer_identity().unwrap().recorded else {
        panic!("own generation has no identity record");
    };
    assert_eq!(inputs.scope_digest, expected_scope);
}

#[test]
fn zit_own_layer_answers_each_new_child_head() {
    let chain = Chain::new(false);
    let guard = chain.client();
    let client = guard.client.as_ref().unwrap();
    let _hang = hang_guard(client.pid().unwrap());
    let folder = &chain.levels[3];
    chain.ensure(client, folder, &chain.commits[3], false);
    let mut failed = Vec::new();
    for (name, body, previous) in [
        ("requestchangedzone", "pub fn requestchangedzone() {}\n", "zonemarker"),
        ("requestnewestzone", "pub fn requestnewestzone() {}\n", "requestchangedzone"),
    ] {
        write(folder, "inside/zone.rs", body);
        git(folder, &["add", "inside/zone.rs"]);
        git(folder, &["commit", "-q", "-m", name]);
        let head = git(folder, &["rev-parse", "HEAD"]);
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            chain.ensure(client, folder, &head, false);
            let view = ::builder::open_layer_base(&chain.state, folder, None).unwrap();
            let nodes = view.nodes_by_file("inside/zone.rs").unwrap();
            assert!(nodes.iter().any(|node| node.name == name));
            assert!(!nodes.iter().any(|node| node.name == previous));
        })).is_err() {
            eprintln!("FAIL: {name}");
            failed.push(name);
        } else {
            eprintln!("PASS: {name}");
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
