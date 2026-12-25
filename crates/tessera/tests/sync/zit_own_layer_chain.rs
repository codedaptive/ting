// codechi:test zit
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::time::Duration;

use ::builder::{EnsureOutcome, LayerState as BuildState};
use ::builder_process::BuilderClient;
use ::search::search::corpus::{search_sidecar_path, SearchReader};
use ::store::location::{database_path, search_index_file_path};
use ::store::registry::{GraphRecord, Registry, StoreState};
use ::store::{LayerOrigin, LayerState, NodeReads, StateRead, Store};

use crate::builder_process_support::{builder_log, client_options, force_kill, wait_for, BUILDER_NO_WATCH};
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
    assert_eq!(search_sidecar_path(&graph.file), search_file);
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
