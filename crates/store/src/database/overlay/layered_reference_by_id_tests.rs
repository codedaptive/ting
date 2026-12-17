// codechi:test rit
mod integration {
    use shared::UnresolvedReference;

    use super::super::layered_reference_by_id::layered_reference_by_id;
    use super::super::layered_row_ids_fixture_tests::{fixture, DEPTH_ONE};
    use crate::database::test_store::reference;

    fn numbered(from: &str, name: &str, file: &str, id: i64) -> Option<UnresolvedReference> {
        Some(UnresolvedReference { row_id: Some(id), ..reference(from, name, file) })
    }

    #[test]
    fn zit_answers_the_reference_the_merged_view_shows_under_each_id() {
        let (_dir, layer) = fixture("layered-reference-by-id");
        let shadow = layer.shadowed_reads().unwrap();
        let cases = [
            ("an in-place overlay row under its base id", 1, numbered("a", "util.get", "a.ts", 1)),
            ("a visible base row", 2, numbered("a", "util.put", "a.ts", 2)),
            ("a base row from a tombstoned path", 3, None),
            ("an overlay row", DEPTH_ONE + 1, numbered("n", "own.ref", "n.ts", DEPTH_ONE + 1)),
            ("the in-place row under its own id", DEPTH_ONE + 2, None),
            ("an unknown base id", 9, None),
            ("an unknown overlay id", DEPTH_ONE + 9, None),
            ("an id of a deeper layer", 2 * DEPTH_ONE + 1, None),
        ];
        for (case, id, expected) in cases {
            assert_eq!(layered_reference_by_id(&layer, &shadow, id).unwrap(), expected, "{case}");
        }
    }
}
