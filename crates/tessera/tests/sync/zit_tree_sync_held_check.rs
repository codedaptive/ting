// codechi:test zit
use std::sync::Arc;

use ::repo_state::{GitVcs, Vcs};
use ::shared::NodeKind;
use ::store::registry::{Registry, StoreState};
use ::store::{LayeredStore, NodeReads, OverlayBase, Store};
use serde_json::json;

use crate::builder_process_support::wait_for;
use crate::builder_service_support::in_process;
use crate::support::{git, temp_tree, write};

#[test]
fn zit_tree_graph_sync_indexes_changed_paths_outside_sparse_cone() {
    let tree = temp_tree("tree-sync-sparse-state");
    let outer = tree.root.join("outer");
    write(&outer, "kept/keep.txt", "kept\n");
    write(&outer, "left/changed.rs", "pub fn outer_marker() {}\n");
    git(&outer, &["init", "-q", "-b", "main"]);
    git(&outer, &["add", "."]);
    git(&outer, &["commit", "-q", "-m", "outer"]);
    git(&outer, &["sparse-checkout", "set", "--cone", "kept"]);
    assert!(!outer.join("left/changed.rs").exists());
    assert!(GitVcs::default().sparse_leaves_out(&outer, "left/changed.rs").unwrap());
    let state = outer.join("state");

    let root = tree.root.join("root");
    write(&root, "left/changed.rs", "pub fn parent_marker() {}\n");
    git(&root, &["init", "-q", "-b", "main"]);
    git(&root, &["config", "ccvcslib.trunk", "main"]);
    git(&root, &["add", "."]);
    git(&root, &["commit", "-q", "-m", "root"]);
    let zone = tree.root.join("zone");
    git(&root, &["worktree", "add", "-q", "-b", "zone", zone.to_str().unwrap(), "main"]);
    git(&root, &["config", "branch.zone.ccvcslibparent", "main"]);
    write(&zone, "left/changed.rs", "pub fn first_marker() {}\n");
    git(&zone, &["add", "left/changed.rs"]);
    git(&zone, &["commit", "-q", "-m", "first"]);
    let first = git(&zone, &["rev-parse", "HEAD"]);
    let request = tree.root.join("request");
    git(&zone, &["worktree", "add", "-q", "-b", "request", request.to_str().unwrap(), "zone"]);
    git(&root, &["config", "branch.request.ccvcslibparent", "zone"]);
    write(&zone, "left/changed.rs", "pub fn working_marker() {}\n");
    write(&request, "left/changed.rs", "pub fn working_marker() {}\n");

    let (mut wire, jobs, _service) = in_process(&state);
    let reply = wire.request("ensure", json!({"projectPath": request}));
    assert_eq!(reply["ok"], true, "{reply}");
    assert_eq!(reply["result"]["kind"], "building", "{reply}");
    assert!(jobs.wait_ended_ok("open", request.to_str().unwrap()), "{:?}", jobs.all());
    assert!(wait_for(|| Registry::open(&state).and_then(|registry| registry.read())
        .is_ok_and(|registry| registry.jobs.is_empty())));
    let registry = Registry::open(&state).unwrap().read().unwrap();
    let first_record = registry.graphs.iter()
        .find(|graph| graph.commit == first && graph.state == StoreState::Published).unwrap();
    assert!(registry.branches.iter().any(|branch| branch.branch == "zone"
        && Some(branch.identity.as_str()) == first_record.identity.as_deref()));
    let parent = first_record.parent.as_deref().unwrap();
    let below: Arc<dyn OverlayBase> = Arc::new(Store::open_graph_reader(&state, parent, "main").unwrap());
    assert!(below.nodes_by_file("left/changed.rs").unwrap().iter().any(|node| node.name == "parent_marker"));
    let first_graph = LayeredStore::open_graph_reader(&state, first_record.identity.as_deref().unwrap(), "zone", below).unwrap();
    let first_names: Vec<_> = first_graph.nodes_by_file("left/changed.rs").unwrap().into_iter().filter(|node| node.kind == NodeKind::Function).map(|node| node.name).collect();
    assert_eq!(first_names, ["first_marker"]);

    git(&zone, &["checkout", "--", "left/changed.rs"]);
    write(&zone, "left/changed.rs", "pub fn second_marker() {}\n");
    git(&zone, &["add", "left/changed.rs"]);
    git(&zone, &["commit", "-q", "-m", "second"]);
    let second = git(&zone, &["rev-parse", "HEAD"]);
    write(&zone, "left/changed.rs", "pub fn working_marker() {}\n");
    assert!(wait_for(|| Registry::open(&state).and_then(|registry| registry.read()).is_ok_and(|registry|
        registry.graphs.iter().any(|graph| graph.commit == second && graph.state == StoreState::Published)
            && registry.jobs.is_empty())));
    let registry = Registry::open(&state).unwrap().read().unwrap();
    let second_record = registry.graphs.iter()
        .find(|graph| graph.commit == second && graph.state == StoreState::Published).unwrap();
    assert_eq!(second_record.parent, first_record.parent);
    assert_eq!(second_record.scope_digest, first_record.scope_digest);
    let below: Arc<dyn OverlayBase> = Arc::new(Store::open_graph_reader(&state, parent, "main").unwrap());
    let second_graph = LayeredStore::open_graph_reader(&state, second_record.identity.as_deref().unwrap(), "zone", below).unwrap();
    let second_names: Vec<_> = second_graph.nodes_by_file("left/changed.rs").unwrap().into_iter().filter(|node| node.kind == NodeKind::Function).map(|node| node.name).collect();
    assert_eq!(second_names, ["second_marker"]);
    let first_names: Vec<_> = first_graph.nodes_by_file("left/changed.rs").unwrap().into_iter().filter(|node| node.kind == NodeKind::Function).map(|node| node.name).collect();
    assert_eq!(first_names, ["first_marker"]);
}
