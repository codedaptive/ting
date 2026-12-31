// codechi:test zut
use std::path::PathBuf;

use super::graph_chain::graph_chain;
use ::store::layer_file::LayerBelow;
use ::store::registry::{GraphRecord, StoreState};

fn graph(graph_id: i64, identity: &str, parent: Option<&str>) -> GraphRecord {
    GraphRecord {
        search_generation: 0,
        superseded_search_index_files: Vec::new(),
        graph_id,
        identity: Some(identity.into()),
        repository: "/repo/.git".into(),
        commit: format!("commit-{identity}"),
        parent: parent.map(str::to_owned),
        scope_digest: format!("scope-{identity}"),
        file: PathBuf::from(format!("/state/graphs/{identity}.db")),
        search_index_file: PathBuf::from(format!("/state/graphs/{identity}.search.db")),
        state: StoreState::Published,
        branches: Vec::new(),
        last_used_at: None,
        unreferenced_since: None,
    }
}

fn below(depth: u32, identity: &str) -> LayerBelow {
    LayerBelow {
        depth,
        identity: identity.into(),
        commit: format!("commit-{identity}"),
        scope_digest: format!("scope-{identity}"),
    }
}

#[test]
fn a_chain_runs_nearest_first_from_depth_one_down_to_the_root_graph() {
    let graphs = [graph(1, "trunk", None), graph(2, "zone", Some("trunk")), graph(3, "other", None)];
    assert_eq!(graph_chain(&graphs, "trunk").ok(), Some(vec![below(1, "trunk")]));
    assert_eq!(graph_chain(&graphs, "zone").ok(), Some(vec![below(1, "zone"), below(2, "trunk")]));
}

#[test]
fn a_chain_through_a_graph_the_registry_does_not_record_or_through_a_loop_is_refused() {
    let missing = [graph(2, "zone", Some("trunk"))];
    assert!(graph_chain(&missing, "zone").is_err());
    assert!(graph_chain(&missing, "trunk").is_err());
    let looped = [graph(1, "a", Some("b")), graph(2, "b", Some("a"))];
    assert!(graph_chain(&looped, "a").is_err());
}
