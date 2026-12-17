// codechi:test zit
//! Longer than its code: each case runs the write on the overlay handle and on a plain index built beside it, compares
//! the two and checks the base file unchanged.

mod integration {
    use super::super::layered_row_id_writes_fixture_tests::{assert_base_unchanged, edge_id, pair, state};
    use super::super::layered_row_ids_fixture_tests::DEPTH_ONE;
    use crate::Store;

    type Ids = fn(&Store) -> Vec<i64>;

    #[test]
    fn zit_handle_deletes_the_merged_edge_each_layered_id_names() {
        let cases: [(&str, Ids, usize, &[(&str, &str)]); 4] = [
            ("a base edge", |store| vec![edge_id(store, "a", "b")], 1, &[("b", "a"), ("n", "b")]),
            ("an overlay edge", |store| vec![edge_id(store, "n", "b")], 1, &[("a", "b"), ("b", "a")]),
            ("a repeated id", |store| vec![edge_id(store, "a", "b"); 2], 1, &[("b", "a"), ("n", "b")]),
            ("a hidden base edge and unknown ids", |_| vec![2, 999, DEPTH_ONE + 9], 0, &[("a", "b"), ("b", "a"), ("n", "b")]),
        ];
        for (case, ids, removed, left) in cases {
            let pair = pair("layered-delete-edges-by-id");
            assert_eq!(pair.handle.delete_edges_by_id(&ids(&pair.handle)).unwrap(), removed, "{case}: handle");
            assert_eq!(pair.plain.delete_edges_by_id(&ids(&pair.plain)).unwrap(), removed, "{case}: plain");
            let shown: Vec<(String, String)> =
                state(&pair.handle).0.into_iter().map(|(source, target, ..)| (source, target)).collect();
            let left: Vec<(String, String)> = left.iter().map(|(s, t)| ((*s).to_owned(), (*t).to_owned())).collect();
            assert_eq!(shown, left, "{case}: edges left");
            assert_eq!(state(&pair.handle), state(&pair.plain), "{case}: handle equals plain");
            assert_base_unchanged(pair, case);
        }
    }
}
