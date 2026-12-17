// codechi:test rit
mod integration {
    use shared::EdgeKind;

    use super::super::layered_edge_by_id::layered_edge_by_id;
    use super::super::layered_row_ids_fixture_tests::{fixture, DEPTH_ONE};
    use crate::database::test_store::edge;

    #[test]
    fn zit_answers_the_edge_the_merged_view_shows_under_each_id() {
        let (_dir, layer) = fixture("layered-edge-by-id");
        let shadow = layer.shadowed_reads().unwrap();
        let cases = [
            ("a visible base edge", 1, Some(edge("a", "b", EdgeKind::Calls, Some(1)))),
            ("a base edge out of a tombstoned path", 2, None),
            ("a base edge the overlay also holds", 3, Some(edge("b", "a", EdgeKind::Calls, Some(3)))),
            ("an overlay edge", DEPTH_ONE + 1, Some(edge("n", "b", EdgeKind::Calls, Some(4)))),
            ("an overlay edge whose key a visible base edge has", DEPTH_ONE + 2, None),
            ("an unknown base id", 9, None),
            ("an unknown overlay id", DEPTH_ONE + 9, None),
            ("an id of a deeper layer", 2 * DEPTH_ONE + 1, None),
        ];
        for (case, id, expected) in cases {
            assert_eq!(layered_edge_by_id(&layer, &shadow, id).unwrap(), expected, "{case}");
        }
    }
}
