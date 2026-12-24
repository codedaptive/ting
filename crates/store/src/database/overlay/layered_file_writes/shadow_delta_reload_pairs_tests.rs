// codechi:test zut
use super::shadow_delta::ShadowDelta;

#[test]
fn reload_pairs_tracks_nodes_and_pair_rows() {
    for (nodes_changed, table, expected) in [
        (false, None, false),
        (true, None, true),
        (false, Some("layer_node_pairs"), true),
        (false, Some("edge_overrides"), false),
    ] {
        let delta = ShadowDelta {
            nodes_changed,
            tables: table.into_iter().map(str::to_owned).collect(),
            ..ShadowDelta::default()
        };
        assert_eq!(delta.reload_pairs(), expected, "nodes={nodes_changed} table={table:?}");
    }
}
