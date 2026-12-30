// codechi:test zit
use crate::database::test_store::{node, reference, writer};
use crate::database::StoreBatch;
use crate::HideCauses;

mod integration {
    use super::*;

    #[test]
    fn zit_failed_references_by_tail_keeps_refs_without_from_node_and_skips_pending() {
        let (_dir, store) = writer("failed-by-tail");
        let mut stored = reference("a", "pkg.alpha", "a.ts");
        stored.line = 20;
        let mut orphan = reference("missing", "other.alpha", "missing.ts");
        orphan.line = 10;
        let mut zeta = reference("a", "pkg.zeta", "a.ts");
        zeta.line = 30;
        let mut pending = reference("a", "late.alpha", "a.ts");
        pending.line = 40;
        store.write_batch(&StoreBatch {
            nodes: &[node("a", "aye", "a.ts", 1)],
            references: &[stored, orphan, zeta, pending],
            ..Default::default()
        }).unwrap();
        let written = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(store.park_references(&written[..3], &HideCauses::new()).unwrap(), 3);

        let found = store.failed_references_by_tail(&["zeta", "alpha", "unknown"]).unwrap();
        assert_eq!(
            found.iter().map(|r| (r.reference_name.as_str(), r.from_node_id.as_str())).collect::<Vec<_>>(),
            [("pkg.alpha", "a"), ("other.alpha", "missing"), ("pkg.zeta", "a")],
        );
        assert!(found[0].row_id.expect("row id") < found[1].row_id.expect("row id"));
        assert!(store.failed_references_by_tail(&[]).unwrap().is_empty());
    }
}
