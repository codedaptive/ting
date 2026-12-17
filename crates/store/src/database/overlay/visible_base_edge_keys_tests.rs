// codechi:test rit
mod integration {
    use std::collections::HashSet;

    use shared::EdgeKind;

    use super::super::overlay_fixture_tests::fixture;
    use super::super::visible_base_edge_keys::visible_base_edge_keys;
    use crate::database::test_store::edge;
    use crate::EdgeKey;

    #[test]
    fn zit_answers_only_the_base_edges_the_overlay_does_not_hide() {
        let f = fixture("visible-base-edge-keys");
        let shadow = f.layer.shadowed_reads().unwrap();
        let keys = visible_base_edge_keys(&*f.layer.base, &shadow, ["b1", "b2", "old-a", "b1"]).unwrap();
        // b1 -> old-a and old-a -> b1 touch a hidden node; b1 -> b2 is overridden.
        assert_eq!(keys, HashSet::from([EdgeKey::from(&edge("b2", "b1", EdgeKind::References, Some(4)))]));
        assert!(visible_base_edge_keys(&*f.layer.base, &shadow, []).unwrap().is_empty());
    }
}
