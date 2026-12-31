// codechi:test zut
use std::path::PathBuf;

use super::pinned_graphs::pinned_graphs;
use ::store::registry::{GraphRecord, RegistryState, StoreState};
use ::store::StoreError;

fn graph(graph_id: i64, identity: Option<&str>) -> GraphRecord {
    GraphRecord {
        search_generation: 0,
        superseded_search_index_files: Vec::new(),
        graph_id,
        identity: identity.map(Into::into),
        repository: "/repo/.git".into(),
        commit: "commit".into(),
        parent: None,
        scope_digest: "scope".into(),
        file: PathBuf::from("/state/graphs/graph.db"),
        search_index_file: PathBuf::from("/state/graphs/graph.search.db"),
        state: StoreState::Published,
        branches: Vec::new(),
        last_used_at: None,
        unreferenced_since: None,
    }
}

#[test]
fn pinned_graphs_gives_each_pin_its_graph_in_pin_order_and_refuses_an_unknown_pin() {
    let registry = RegistryState {
        graphs: vec![graph(1, Some("main")), graph(2, None), graph(3, Some("zone"))],
        branches: vec![],
        own_layers: vec![],
        jobs: vec![],
        rebuilt_at: None,
        leases: vec![],
    };
    let rows: [(&str, &[&str], Option<&[(&str, i64)]>); 3] = [
        ("nearest first", &["zone", "main"], Some(&[("zone", 3), ("main", 1)])),
        ("no pin", &[], Some(&[])),
        ("one pin unknown", &["zone", "gone"], None),
    ];
    for (name, nearest, want) in rows {
        let nearest: Vec<String> = nearest.iter().map(|pin| pin.to_string()).collect();
        match (pinned_graphs(&registry, &nearest), want) {
            (Ok(pins), Some(want)) => {
                let got: Vec<(&str, i64)> = pins.iter().map(|(pin, graph)| (*pin, graph.graph_id)).collect();
                assert_eq!(got, want, "{name}");
            }
            (Err(StoreError::NotInRegistry { what }), None) => assert!(what.contains("gone"), "{name}: {what}"),
            (got, _) => panic!("{name}: {got:?}"),
        }
    }
}
