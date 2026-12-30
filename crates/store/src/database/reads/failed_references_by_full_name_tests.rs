// codechi:test zit
use crate::database::test_store::{node, reference, writer};
use crate::database::StoreBatch;
use crate::HideCauses;

mod integration {
    use super::*;

    #[test]
    fn zit_by_full_name_keeps_orphan_with_row_id() {
        let (_dir, store) = writer("by-full-name-orphan");
        store.write_batch(&StoreBatch {
            references: &[reference("missing", "pkg.alpha", "missing.ts")],
            ..Default::default()
        }).unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        let stored_id = pending[0].row_id.expect("pending row id");
        assert_eq!(store.park_references(&pending, &HideCauses::new()).unwrap(), 1);
        let rows = store.failed_references_by_full_name(&["pkg.alpha"]).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!((rows[0].from_node_id.as_str(), rows[0].reference_name.as_str()), ("missing", "pkg.alpha"));
        assert_eq!(rows[0].row_id, Some(stored_id));
    }

    #[test]
    fn zit_by_full_name_filters_and_orders_failed_rows() {
        let (_dir, store) = writer("by-full-name-order");
        let mut alpha_first = reference("a", "pkg.alpha", "a.ts");
        alpha_first.line = 2;
        let mut alpha_second = reference("missing", "pkg.alpha", "missing.ts");
        alpha_second.line = 3;
        let mut pending = reference("a", "pkg.alpha", "a.ts");
        pending.line = 5;
        store.write_batch(&StoreBatch {
            nodes: &[node("a", "source", "a.ts", 1)],
            references: &[reference("a", "pkg.zeta", "a.ts"), alpha_first, alpha_second, reference("a", "other.alpha", "a.ts"), pending],
            ..Default::default()
        }).unwrap();
        let refs = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(store.park_references(&refs[..4], &HideCauses::new()).unwrap(), 4);
        let rows = store.failed_references_by_full_name(&["pkg.zeta", "pkg.alpha", "pkg.alpha"]).unwrap();
        assert_eq!(rows.iter().map(|r| (r.reference_name.as_str(), r.line)).collect::<Vec<_>>(), [("pkg.alpha", 2), ("pkg.alpha", 3), ("pkg.zeta", 1)]);
        assert!(rows[0].row_id.unwrap() < rows[1].row_id.unwrap());
        assert!(store.failed_references_by_full_name(&[]).unwrap().is_empty());
    }
}
