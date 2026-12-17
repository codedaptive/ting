// codechi:test rit
use shared::{EdgeKind, ReferenceKind, UnresolvedReference};
use super::layered_failed_references_named_tests::fixture;
use crate::ReferenceReads;

fn without_ids(mut rows: Vec<UnresolvedReference>) -> Vec<UnresolvedReference> {
    for row in &mut rows { row.row_id = None; }
    rows
}

mod integration {
    use super::*;

    #[test]
    fn zit_failed_from_nodes_matches_merged_view_and_filters() {
        let f = fixture("failed-from-nodes-merged");
        let ids = ["new", "old", "gone", "b", "b", "missing"];
        let kinds = [ReferenceKind::Edge(EdgeKind::Calls), ReferenceKind::Edge(EdgeKind::References)];
        let rows = ReferenceReads::failed_references_from_nodes(&f.layer, &ids, &kinds).unwrap();
        let expected = ReferenceReads::failed_references_from_nodes(&f.oracle, &ids, &kinds).unwrap();
        assert_eq!(rows.iter().map(|r| (r.from_node_id.as_str(), r.reference_name.as_str())).collect::<Vec<_>>(), [("b", "pkg.keep"), ("b", "pkg.replace"), ("b", "pkg.copied"), ("new", "pkg.new")]);
        assert_eq!(rows[0].row_id, Some(f.base_id));
        assert!(rows[3].row_id.unwrap() >= (1_i64 << 40));
        assert_eq!(without_ids(rows), without_ids(expected));
        assert!(ReferenceReads::failed_references_from_nodes(&f.layer, &[], &kinds).unwrap().is_empty());
        assert!(ReferenceReads::failed_references_from_nodes(&f.layer, &ids, &[]).unwrap().is_empty());
        assert!(ReferenceReads::failed_references_from_nodes(&f.layer, &["b"], &[ReferenceKind::Edge(EdgeKind::References)]).unwrap().is_empty());
    }
}
