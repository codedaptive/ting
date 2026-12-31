// codechi:test rit
mod integration {
    use ::shared::{EdgeKind, ReferenceKind};
    use crate::database::test_store::{reference, writer};
    use crate::database::StoreBatch;
    use crate::HideCauses;

    #[test]
    fn zit_failed_references_from_nodes_filters_and_orders_by_node_then_row_id() {
        let (_dir, store) = writer("failed-from-order");
        let mut b_extends = reference("b", "Base", "b.ts");
        b_extends.reference_kind = ReferenceKind::Edge(EdgeKind::Extends);
        b_extends.line = 10;
        let mut a_zeta = reference("a", "Zeta", "a.ts");
        a_zeta.reference_kind = ReferenceKind::Edge(EdgeKind::Implements);
        a_zeta.line = 20;
        let mut a_alpha = reference("a", "Alpha", "a.ts");
        a_alpha.reference_kind = ReferenceKind::Edge(EdgeKind::Extends);
        a_alpha.line = 30;
        let mut wrong_kind = reference("a", "Call", "a.ts");
        wrong_kind.line = 40;
        let mut pending = reference("a", "Pending", "a.ts");
        pending.reference_kind = ReferenceKind::Edge(EdgeKind::Implements);
        pending.line = 50;
        let mut other_node = reference("c", "Other", "c.ts");
        other_node.reference_kind = ReferenceKind::Edge(EdgeKind::Extends);
        other_node.line = 60;
        store.write_batch(&StoreBatch {
            references: &[b_extends, a_zeta, a_alpha, wrong_kind, other_node, pending],
            ..Default::default()
        }).unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(store.park_references(&pending[..5], &HideCauses::new()).unwrap(), 5);
        let kinds = [ReferenceKind::Edge(EdgeKind::Implements), ReferenceKind::Edge(EdgeKind::Extends)];

        let found = store.failed_references_from_nodes(&["b", "a", "a"], &kinds).unwrap();
        assert_eq!(found.iter().map(|r| (
            r.from_node_id.as_str(), r.reference_name.as_str(), r.line, r.reference_kind
        )).collect::<Vec<_>>(), [
            ("a", "Zeta", 20, ReferenceKind::Edge(EdgeKind::Implements)),
            ("a", "Alpha", 30, ReferenceKind::Edge(EdgeKind::Extends)),
            ("b", "Base", 10, ReferenceKind::Edge(EdgeKind::Extends)),
        ]);
        let ids: Vec<_> = found.iter().map(|r| r.row_id.expect("row id")).collect();
        assert!(ids[0] < ids[1]);
        assert_ne!(ids[1], ids[2]);
    }

    #[test]
    fn zit_failed_references_from_nodes_empty_inputs_or_unknown_ids_return_nothing() {
        let (_dir, store) = writer("failed-from-empty");
        let mut reference = reference("a", "Iface", "a.ts");
        reference.reference_kind = ReferenceKind::Edge(EdgeKind::Implements);
        store.write_batch(&StoreBatch {
            references: &[reference],
            ..Default::default()
        }).unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        store.park_references(&pending, &HideCauses::new()).unwrap();
        let kinds = [ReferenceKind::Edge(EdgeKind::Implements)];
        assert!(store.failed_references_from_nodes(&[], &kinds).unwrap().is_empty());
        assert!(store.failed_references_from_nodes(&["a"], &[]).unwrap().is_empty());
        assert!(store.failed_references_from_nodes(&["missing"], &kinds).unwrap().is_empty());
    }
}
