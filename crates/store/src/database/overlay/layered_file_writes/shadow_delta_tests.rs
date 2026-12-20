use super::shadow_delta::ShadowDelta;

#[test]
fn shadow_delta_refreshes_only_affected_indexes() {
    for (names, nodes_changed, in_place_removed, expected) in [
        (vec![], false, None, (false, false, false)),
        (vec!["project_metadata"], false, None, (false, false, false)),
        (vec!["edge_overrides"], false, None, (true, false, false)),
        (vec!["reference_overrides"], false, None, (false, true, true)),
        (vec!["unresolved_refs"], false, None, (false, false, true)),
        (vec!["unresolved_refs"], false, Some(vec![]), (false, false, false)),
        (vec!["unresolved_refs"], false, Some(vec![7]), (false, false, false)),
        (vec!["reference_overrides", "unresolved_refs"], false, Some(vec![7]), (false, true, true)),
        (vec!["edge_overrides", "reference_overrides"], false, None, (true, true, true)),
        (vec![], true, Some(vec![]), (false, false, true)),
    ] {
        let delta = ShadowDelta {
            tables: names.iter().map(|name| name.to_string()).collect(),
            nodes_changed,
            in_place_removed,
        };
        assert_eq!(
            (delta.reload_edges(), delta.reload_references(), delta.rebuild_in_place()),
            expected,
            "{names:?} nodes={nodes_changed} removed={:?}", delta.in_place_removed,
        );
    }
}
