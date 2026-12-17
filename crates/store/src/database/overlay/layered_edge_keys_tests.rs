// codechi:test rit
mod integration {
    use shared::EdgeKind;

    use super::super::layered_edge_keys::layered_edge_keys;
    use super::super::layered_row_ids_fixture_tests::{fixture, DEPTH_ONE};
    use crate::database::keys::EdgeKey;
    use crate::database::test_store::edge;

    #[test]
    fn zit_keys_the_edge_the_merged_view_shows_under_each_id() {
        let (_dir, layer) = fixture("layered-edge-keys");
        let shadow = layer.write_shadow().unwrap();
        // 1: base `a -> b`; 2: base `g -> b`, tombstoned; 3: base `b -> a`; DEPTH_ONE + 1: overlay `n -> b`;
        // DEPTH_ONE + 2: overlay `b -> a`, which answers under base id 3; 9: unknown; 1 again.
        let ids = [1, 2, 3, DEPTH_ONE + 1, DEPTH_ONE + 2, 9, 1];
        let key = |source: &str, target: &str, line: u32| EdgeKey::from(&edge(source, target, EdgeKind::Calls, Some(line)));
        assert_eq!(
            layered_edge_keys(&layer, &shadow, &ids).unwrap(),
            [key("a", "b", 1), key("b", "a", 3), key("n", "b", 4), key("a", "b", 1)]
        );
    }
}
