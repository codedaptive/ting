// codechi:test zit
mod integration {
    use shared::{EdgeKind, ReferenceKind};

    use super::super::delete_rows_with_ids::delete_rows_with_ids;
    use crate::database::test_store::{edge, reference, writer};
    use crate::StoreBatch;

    #[test]
    fn zit_deletes_only_rows_matching_the_selected_columns_and_ids() {
        let (_dir, store) = writer("delete-rows-with-ids");
        store
            .write_batch(&StoreBatch {
                edges: &[edge("a", "b", EdgeKind::Calls, Some(1)), edge("b", "a", EdgeKind::Calls, Some(2))],
                references: &[reference("a", "x", "a.ts"), reference("b", "y", "b.ts")],
                ..Default::default()
            })
            .unwrap();
        let columns = &[("edges", "source"), ("unresolved_refs", "from_node_id")];
        let kinds = &[ReferenceKind::Edge(EdgeKind::Calls)];
        for (ids, expected_a) in [(&[][..], 1), (&["a"][..], 0)] {
            store.write_transaction(|rows| delete_rows_with_ids(rows, columns, ids)).unwrap();
            for (id, expected) in [("a", expected_a), ("b", 1)] {
                assert_eq!(store.edges_out(id, &[]).unwrap().len(), expected, "{ids:?}: {id}");
                assert_eq!(store.references_from(id, kinds).unwrap().len(), expected, "{ids:?}: {id}");
            }
        }
    }
}
