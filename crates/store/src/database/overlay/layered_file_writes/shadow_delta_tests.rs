use std::collections::HashMap;

use super::shadow_delta::ShadowDelta;

#[test]
fn shadow_delta_refreshes_only_affected_indexes() {
    for (names, nodes_changed, in_place, expected) in [
        (vec![], false, None, (false, false, false)),
        (vec!["project_metadata"], false, None, (false, false, false)),
        (vec!["edge_overrides"], false, None, (true, false, false)),
        (vec!["reference_overrides"], false, None, (false, true, true)),
        (vec!["unresolved_refs"], false, None, (false, false, true)),
        (vec!["unresolved_refs"], false, Some((vec![], None)), (false, false, false)),
        (vec!["unresolved_refs"], false, Some((vec![7], None)), (false, false, false)),
        (vec!["reference_overrides", "unresolved_refs"], false, Some((vec![7], None)), (false, true, true)),
        (vec!["reference_overrides", "unresolved_refs"], false, Some((vec![7], Some((vec![], HashMap::new())))), (false, false, false)),
        (vec!["reference_overrides"], true, Some((vec![], Some((vec![], HashMap::new())))), (false, false, true)),
        (vec!["edge_overrides", "reference_overrides"], false, None, (true, true, true)),
        (vec![], true, Some((vec![], None)), (false, false, true)),
    ] {
        let delta = ShadowDelta {
            tables: names.iter().map(|name| name.to_string()).collect(),
            nodes_changed,
            in_place,
        };
        assert_eq!(
            (delta.reload_edges(), delta.reload_references(), delta.rebuild_in_place()),
            expected,
            "{names:?} nodes={nodes_changed} in_place={:?}", delta.in_place,
        );
    }
}
