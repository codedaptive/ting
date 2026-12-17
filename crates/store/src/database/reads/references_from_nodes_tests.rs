// codechi:test rit
//! `Store::references_from_nodes`: many nodes' references of the kinds asked, by node, name, then row id.

mod integration {
    use ::shared::EdgeKind;
    use ::shared::ReferenceKind;
    use crate::database::test_references::with_references;

    #[test]
    fn zit_reads_several_nodes_by_node_then_name_then_row_id() {
        let (_dir, store) = with_references("refs-from-nodes");
        let kinds = [
            ReferenceKind::Edge(EdgeKind::Calls),
            ReferenceKind::Edge(EdgeKind::Implements),
        ];
        // Ids in any order and repeated; `a1`'s extends and function_ref rows are not asked for.
        let found: Vec<(String, String, u32)> = store
            .references_from_nodes(&["b1", "a2", "a1", "a1"], &kinds)
            .expect("read")
            .into_iter()
            .map(|r| (r.from_node_id, r.reference_name, r.line))
            .collect();
        let expected = [
            ("a1", "alpha", 3),
            ("a1", "alpha", 5),
            ("a1", "alpha", 8),
            ("a1", "zeta", 1),
            ("a2", "alpha", 4),
            ("b1", "Iface", 7),
        ];
        let expected: Vec<(String, String, u32)> = expected
            .iter()
            .map(|&(f, n, l)| (f.to_string(), n.to_string(), l))
            .collect();
        assert_eq!(found, expected);
    }

    #[test]
    fn zit_no_ids_no_kinds_or_unknown_ids_read_nothing() {
        let (_dir, store) = with_references("refs-from-nodes-empty");
        let calls = [ReferenceKind::Edge(EdgeKind::Calls)];
        assert!(store
            .references_from_nodes(&[], &calls)
            .expect("read")
            .is_empty());
        assert!(store
            .references_from_nodes(&["a1"], &[])
            .expect("read")
            .is_empty());
        assert!(store
            .references_from_nodes(&["zz"], &calls)
            .expect("read")
            .is_empty());
    }
}
