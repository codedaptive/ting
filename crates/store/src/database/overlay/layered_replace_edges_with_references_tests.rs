// codechi:test rit
//! Longer than its code: each case runs the write on the overlay handle and on a plain index built beside it, compares
//! the two and checks the base file unchanged; the refusal case adds a trigger to the overlay file.

mod integration {
    use shared::UnresolvedReference;

    use super::super::layered_row_id_writes_fixture_tests::{assert_base_unchanged, edge_id, named, pair, state};
    use crate::database::test_store::reference;
    use crate::Store;

    type Ids = fn(&Store) -> Vec<i64>;

    #[test]
    fn zit_handle_turns_the_merged_edge_each_layered_id_names_into_references() {
        let cases: [(&str, Ids, Vec<UnresolvedReference>, usize, &[(&str, &str)]); 3] = [
            (
                "a base edge",
                |store| vec![edge_id(store, "a", "b")],
                vec![reference("a", "b", "a.ts")],
                1,
                &[("a", "b"), ("a", "dup"), ("a", "dup"), ("n", "own")],
            ),
            (
                "an overlay edge",
                |store| vec![edge_id(store, "n", "b")],
                vec![reference("n", "b", "n.ts")],
                1,
                &[("a", "dup"), ("a", "dup"), ("n", "b"), ("n", "own")],
            ),
            ("a hidden base edge and an unknown id", |_| vec![2, 999], Vec::new(), 0, &[("a", "dup"), ("a", "dup"), ("n", "own")]),
        ];
        for (case, ids, references, removed, pending) in cases {
            let pair = pair("layered-replace-edges");
            let handle = pair.handle.replace_edges_with_references(&ids(&pair.handle), &references).unwrap();
            assert_eq!(handle, removed, "{case}: handle");
            let plain = pair.plain.replace_edges_with_references(&ids(&pair.plain), &references).unwrap();
            assert_eq!(plain, removed, "{case}: plain");
            assert_eq!(state(&pair.handle).1, named(pending), "{case}: pending");
            assert_eq!(state(&pair.handle), state(&pair.plain), "{case}: handle equals plain");
            assert_base_unchanged(pair, case);
        }
    }

    #[test]
    fn zit_handle_keeps_the_edges_when_a_reference_cannot_be_stored() {
        let pair = pair("layered-replace-edges-refused");
        let overlay = rusqlite::Connection::open(pair.handle.path()).unwrap();
        overlay
            .execute_batch("CREATE TRIGGER refuse_refs BEFORE INSERT ON unresolved_refs BEGIN SELECT RAISE(ABORT, 'refused'); END;")
            .unwrap();
        drop(overlay);
        let before = state(&pair.handle);
        let ids = [edge_id(&pair.handle, "a", "b"), edge_id(&pair.handle, "n", "b")];
        assert!(pair.handle.replace_edges_with_references(&ids, &[reference("a", "b", "a.ts")]).is_err());
        assert_eq!(state(&pair.handle), before);
        assert_eq!(before.0.len(), 3);
        assert_base_unchanged(pair, "refused");
    }
}
