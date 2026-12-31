// codechi:test rit
mod integration {
    use shared::{EdgeKind, UnresolvedReference};

    use super::super::layered_row_ids::LayeredRowIds;
    use super::super::layered_row_ids_fixture_tests::by_id;
    use crate::database::test_store::{edge, reference, seeded};

    /// `seeded` writes its edges in order, so they are rows 1 to 4, and its one reference is row 1.
    #[test]
    fn zit_a_full_index_answers_its_own_rows_by_their_row_ids() {
        let (_dir, store) = seeded("store-layered-row-ids");
        let a2_out = [(2, edge("a2", "b1", EdgeKind::Calls, Some(6))), (4, edge("a2", "a1", EdgeKind::References, Some(7)))];
        assert_eq!(by_id(store.edges_out_of_with_ids(&["a2", "a2", "missing"]).unwrap()), a2_out);
        let into_b1 = [(1, edge("a1", "b1", EdgeKind::Calls, Some(2))), (2, edge("a2", "b1", EdgeKind::Calls, Some(6)))];
        assert_eq!(by_id(store.edges_into_with_ids(&["b1", "missing"]).unwrap()), into_b1);
        assert!(store.edges_out_of_with_ids(&[]).unwrap().is_empty());
        assert_eq!(store.edge_by_row_id(3).unwrap(), Some(edge("b1", "a2", EdgeKind::Calls, None)));
        assert_eq!(store.edge_by_row_id(5).unwrap(), None);
        let store_get = UnresolvedReference { row_id: Some(1), ..reference("a1", "store.get", "a.ts") };
        assert_eq!(store.reference_by_row_id(1).unwrap(), Some(store_get));
        assert_eq!(store.reference_by_row_id(2).unwrap(), None);
    }

    #[test]
    fn zit_node_targets_by_names_returns_each_matching_row_once() {
        let (_dir, store) = seeded("store-node-targets");
        let mut targets = store.node_targets_by_names(&["alpha", "missing", "alpha"]).unwrap();
        targets.sort();
        assert_eq!(targets, [(1, "a1".into(), "alpha".into()), (3, "b1".into(), "alpha".into())]);
    }
}
