// codechi:test zut
use super::recorded_pinned_graph;
use ::store::registry::{GraphRecord, RegistryState, StoreState};

#[test]
fn newest_pinned_graph_matches_recorded_branch_and_parent() {
    let graph = |graph_id, identity: &str, parent: Option<&str>, scope: &str, state| GraphRecord {
        search_generation: 0,
        superseded_search_index_files: Vec::new(),
        graph_id,
        identity: Some(identity.into()),
        repository: "/repo/.git".into(),
        commit: format!("c{graph_id}"),
        parent: parent.map(str::to_owned),
        scope_digest: scope.into(),
        file: format!("/graphs/{identity}.db").into(),
        search_index_file: format!("/graphs/{identity}.search").into(),
        state,
        branches: vec!["main".into(), "topic".into()],
        last_used_at: None,
        unreferenced_since: None,
    };
    let base = Some("base");
    let state = RegistryState {
        graphs: vec![
            graph(9, "new", base, "scope-new", StoreState::Published),
            graph(7, "old", base, "scope-old", StoreState::Published),
            graph(8, "mid", base, "scope-mid", StoreState::Published),
            graph(3, "root", None, "scope-root", StoreState::Published),
            graph(10, "prep", base, "scope-prep", StoreState::Preparing),
            graph(11, "pub", base, "scope-pub", StoreState::Publishing),
            graph(12, "ret", base, "scope-ret", StoreState::Retiring),
        ],
        branches: vec![],
        own_layers: vec![],
        jobs: vec![],
        rebuilt_at: None,
        leases: vec![],
    };
    for (name, pins, branch, parent, expected) in [
        ("root member", ["root", "old"], "topic", None, Some((3, "scope-root"))),
        ("not pinned", ["root", "other"], "topic", base, None),
        ("not a member", ["old", "new"], "missing", base, None),
        ("different parent", ["old", "new"], "topic", Some("other"), None),
        ("no parent requested", ["old", "new"], "topic", None, None),
        (
            "branch moved and scope changed",
            ["root", "old"],
            "topic",
            base,
            Some((7, "scope-old")),
        ),
        ("newest first", ["old", "new"], "topic", base, Some((9, "scope-new"))),
        ("newest last", ["mid", "old"], "topic", base, Some((8, "scope-mid"))),
        ("preparing never pinned", ["old", "prep"], "topic", base, Some((7, "scope-old"))),
        ("publishing never pinned", ["old", "pub"], "topic", base, Some((7, "scope-old"))),
        ("only in progress pinned", ["prep", "pub"], "topic", base, None),
        ("retiring still pinned", ["old", "ret"], "topic", base, Some((12, "scope-ret"))),
    ] {
        assert_eq!(
            recorded_pinned_graph(&state, &pins.map(str::to_owned), branch, parent)
                .map(|graph| (graph.graph_id, graph.scope_digest.as_str())),
            expected,
            "{name}"
        );
    }
}
