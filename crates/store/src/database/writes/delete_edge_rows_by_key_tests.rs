// codechi:test zit
mod integration {
    use ::shared::EdgeKind;

    use super::super::delete_edge_rows_by_key::delete_edge_rows_by_key;
    use crate::database::test_store::seeded;
    use crate::EdgeKey;

    fn b1_to_a2(line: Option<u32>) -> EdgeKey {
        EdgeKey { source: "b1".into(), target: "a2".into(), kind: EdgeKind::Calls, line, col: None }
    }

    #[test]
    fn zit_absent_coordinates_match_the_stored_absent_row() {
        let (_dir, store) = seeded("edge-rows-key-absent");
        let removed = store
            .write_transaction(|rows| delete_edge_rows_by_key(rows, &[b1_to_a2(None)]))
            .unwrap();
        assert_eq!(removed, 1);
        assert!(store.edges_out("b1", &[]).unwrap().is_empty());
    }

    #[test]
    fn zit_a_different_line_matches_nothing() {
        let (_dir, store) = seeded("edge-rows-key-line");
        let removed = store
            .write_transaction(|rows| delete_edge_rows_by_key(rows, &[b1_to_a2(Some(9))]))
            .unwrap();
        assert_eq!(removed, 0);
        assert_eq!(store.edges_out("b1", &[]).unwrap().len(), 1);
    }
}
