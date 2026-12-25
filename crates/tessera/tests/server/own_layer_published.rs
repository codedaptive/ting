// codechi:test zit
use ::builder::{BuilderRequest, BuilderService, BuilderToServer};
use ::builder_process::BuilderProcessOptions;
use ::cli_host::{open_project_over_chain, open_status_over_chain};
use ::shared::test_repo::{git, TempDir};
use ::tool_support::project::with_indexed_project;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

pub(crate) fn layered(root: &Path, publish_in: Option<&Path>) {
    std::fs::write(root.join("base.rs"), "pub fn base() {}\n").unwrap();
    git(root, &["init", "-q", "-b", "main"]);
    git(root, &["config", "ccvcslib.trunk", "main"]);
    git(root, &["add", "."]);
    git(root, &["commit", "-q", "-m", "main"]);
    git(root, &["checkout", "-q", "-b", "b1"]);
    git(root, &["config", "branch.b1.ccvcslibparent", "main"]);
    let Some(state) = publish_in else { return };
    std::fs::write(root.join("child.rs"), "pub fn child() {}\n").unwrap();
    git(root, &["add", "child.rs"]);
    git(root, &["commit", "-q", "-m", "child"]);
    let mut options = BuilderProcessOptions::new(state).service;
    options.home = Some(state.to_path_buf());
    let watch_options = options.watch_options;
    options.watch_options = Arc::new(move || {
        let mut options = watch_options();
        options.watch.probe.env = Some([("CCTING_NO_WATCH".into(), "1".into())].into());
        options
    });
    options.send = Arc::new(|message| {
        if let BuilderToServer::Reply(reply) = message {
            assert!(reply.ok, "{reply:?}");
        }
    });
    let builder = BuilderService::start(options).unwrap();
    builder.handle(BuilderRequest::Init { id: 1, root: root.to_str().unwrap().into(), folder: None });
    builder.stop(Duration::from_secs(60));
}

#[test]
fn zit_open_status_over_chain_opens_the_published_own_layer() {
    let stack = TempDir::new("status-chain-built");
    let state = TempDir::new("status-chain-built-state");
    layered(&stack.path, Some(&state.path));
    let project = open_status_over_chain(&state.path, &stack.path, None).unwrap();
    assert!(project.db_path.file_name().unwrap().to_str().unwrap().starts_with("ccting-own-"));
}

#[test]
fn zit_open_project_over_chain_opens_the_published_own_layer() {
    let stack = TempDir::new("project-chain-built");
    let state = TempDir::new("project-chain-built-state");
    layered(&stack.path, Some(&state.path));
    let handle = open_project_over_chain(&state.path, &stack.path, None).unwrap();
    with_indexed_project(handle.as_ref(), |project| {
        assert!(project.db_path().file_name().unwrap().to_str().unwrap().starts_with("ccting-own-"));
    }).unwrap();
}

#[test]
fn zit_index_built_in_is_true_for_a_published_own_layer() {
    let stack = TempDir::new("index-built-own-layer");
    let state = TempDir::new("index-built-own-layer-state");
    layered(&stack.path, Some(&state.path));
    assert!(::server_core::anchor::index_built_in(Some(&state.path), &stack.path, None));
}

#[test]
fn zit_open_project_over_chain_reads_the_trunk_from_the_root_graph_and_the_branch_from_the_own_layer() {
    let stack = TempDir::new("project-chain-root-graph");
    let state = TempDir::new("project-chain-root-graph-state");
    layered(&stack.path, Some(&state.path));
    let handle = open_project_over_chain(&state.path, &stack.path, None).unwrap();
    with_indexed_project(handle.as_ref(), |project| {
        assert!(project.has_base());
        for name in ["base", "child"] {
            let hits = project.search_nodes(name, &[], 10).unwrap();
            assert!(hits.iter().any(|hit| hit.node.name == name), "{name}: {:?}",
                hits.iter().map(|hit| &hit.node.name).collect::<Vec<_>>());
        }
    }).unwrap();
}
