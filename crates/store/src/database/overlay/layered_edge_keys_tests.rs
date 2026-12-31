// codechi:test rit
mod integration {
    use std::collections::BTreeSet;

    use shared::EdgeKind;

    use super::super::layered_edge_keys::layered_edge_keys;
    use super::super::layered_row_ids_fixture_tests::{fixture, DEPTH_ONE};
    use crate::database::keys::{EdgeKey, HideCauses};
    use crate::database::test_store::edge;
    use crate::layer_file::OverrideCause;

    #[test]
    fn zit_keys_the_edge_the_merged_view_shows_under_each_id() {
        let (_dir, layer) = fixture("layered-edge-keys");
        let shadow = layer.write_shadow().unwrap();
        let ids = [1, 2, 3, DEPTH_ONE + 1, DEPTH_ONE + 2, 9, 1];
        let named = |text: &str| BTreeSet::from([OverrideCause::Name(text.into())]);
        let causes = HideCauses::from([
            (1, named("one")),
            (2, named("hidden")),
            (3, named("three")),
            (DEPTH_ONE + 2, named("shadowed")),
            (9, named("unknown")),
        ]);
        let key = |source: &str, target: &str, line: u32| EdgeKey::from(&edge(source, target, EdgeKind::Calls, Some(line)));
        let (keys, key_causes) = layered_edge_keys(&layer, &shadow, &ids, &causes).unwrap();
        assert_eq!(keys, [key("a", "b", 1), key("b", "a", 3), key("n", "b", 4), key("a", "b", 1)]);
        assert_eq!(key_causes, HideCauses::from([(key("a", "b", 1), named("one")), (key("b", "a", 3), named("three"))]));
    }
}
