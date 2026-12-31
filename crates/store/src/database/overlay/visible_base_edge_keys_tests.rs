// codechi:test rit
mod integration {
    use std::collections::HashMap;

    use shared::EdgeKind;

    use super::super::overlay_fixture_tests::fixture;
    use super::super::visible_base_edge_keys::visible_base_edge_keys;
    use crate::database::test_store::edge;
    use crate::EdgeKey;

    #[test]
    fn zit_answers_only_the_base_edges_the_overlay_does_not_hide() {
        let f = fixture("visible-base-edge-keys");
        let pair = crate::NodePair { base_node_id: "old-a".into(), layer_node_id: "new-a".into() };
        let shadow = f.layer.unpinned_shadow().unwrap().with_pairs(vec![pair]);
        let keys = visible_base_edge_keys(&*f.layer.base, &shadow, ["b1", "b2", "old-a", "b1"]).unwrap();
        let unchanged = EdgeKey::from(&edge("b2", "b1", EdgeKind::References, Some(4)));
        let shown = EdgeKey::from(&edge("b1", "new-a", EdgeKind::Calls, Some(1)));
        let below = EdgeKey::from(&edge("b1", "old-a", EdgeKind::Calls, Some(1)));
        assert_eq!(keys, HashMap::from([(shown, below), (unchanged.clone(), unchanged)]));
        assert!(visible_base_edge_keys(&*f.layer.base, &shadow, []).unwrap().is_empty());
    }
}
