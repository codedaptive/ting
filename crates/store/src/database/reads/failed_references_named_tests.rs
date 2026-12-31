// codechi:test rit
use ::shared::{EdgeKind, Language, ReferenceKind};
use crate::database::test_store::{node, reference, writer};
use crate::database::StoreBatch;
use crate::HideCauses;

mod integration {
    use super::*;

    #[test]
    fn zit_failed_references_named_filters_orders_and_pairs_from_nodes() {
        let (_dir, store) = writer("failed-named-order");
        let nodes = [node("b", "bee", "b.py", 8), node("a", "aye", "a.ts", 3)];
        let mut alpha = reference("a", "pkg.alpha", "ref.ts");
        alpha.reference_kind = ReferenceKind::Edge(EdgeKind::Implements);
        alpha.line = 20;
        let mut python = reference("b", "other.alpha", "ref.py");
        python.language = Some(Language::Python);
        python.line = 30;
        let mut zeta = reference("b", "pkg.zeta", "ref.py");
        zeta.line = 10;
        let mut missing = reference("missing", "pkg.alpha", "missing.ts");
        missing.line = 40;
        let mut pending = reference("a", "pkg.alpha", "a.ts");
        pending.line = 50;
        store.write_batch(&StoreBatch {
            nodes: &nodes,
            references: &[zeta, alpha, python, missing, pending],
            ..Default::default()
        }).unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        assert_eq!(store.park_references(&pending[..4], &HideCauses::new()).unwrap(), 4);

        let found = store.failed_references_named(&["zeta", "alpha", "alpha"]).unwrap();
        assert_eq!(found.iter().map(|(r, n)| (
            r.reference_name.as_str(), r.line, r.from_node_id.as_str(),
            n.id.as_str(), n.file_path.as_str()
        )).collect::<Vec<_>>(), [
            ("pkg.alpha", 20, "a", "a", "a.ts"),
            ("other.alpha", 30, "b", "b", "b.py"),
            ("pkg.zeta", 10, "b", "b", "b.py"),
        ]);
        let ids: Vec<_> = found.iter().map(|(r, _)| r.row_id.expect("row id")).collect();
        assert!(ids[0] < ids[1]);
        assert_ne!(ids[1], ids[2]);
    }

    #[test]
    fn zit_failed_references_named_uses_tail_and_handles_empty_or_unknown_names() {
        let (_dir, store) = writer("failed-named-tail");
        store.write_batch(&StoreBatch {
            nodes: &[node("a", "aye", "a.ts", 1)],
            references: &[reference("a", "util.greet", "a.ts")],
            ..Default::default()
        }).unwrap();
        let pending = store.pending_references_after(0, 10, None).unwrap();
        store.park_references(&pending, &HideCauses::new()).unwrap();
        let found = store.failed_references_named(&["greet"]).unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0.reference_name, "util.greet");
        assert!(found[0].0.row_id.is_some());
        assert!(store.failed_references_named(&[]).unwrap().is_empty());
        assert!(store.failed_references_named(&["util.greet"]).unwrap().is_empty());
        assert!(store.failed_references_named(&["missing"]).unwrap().is_empty());
    }
}
