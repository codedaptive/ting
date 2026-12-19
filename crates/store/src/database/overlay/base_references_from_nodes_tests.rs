// codechi:test zit
mod integration {
    use shared::{EdgeKind, ReferenceKind};

    use super::super::base_references_from_nodes::BaseReferencesFromNodes;
    use super::super::overlay_fixture_tests::fixture;

    #[test]
    fn zit_write_handle_reads_the_stack_instead_of_local_rows() {
        let f = fixture("batch-base-handle");
        let store = f.layer.into_store();
        let kinds = [ReferenceKind::Edge(EdgeKind::Calls)];
        let rows = store.references_from_nodes_base(&["b2", "b1", "old-a"], &kinds).unwrap();
        let ids: Vec<_> = rows.iter().map(|row| (row.reference_name.as_str(), row.row_id)).collect();
        assert_eq!(ids, [("replace", Some(2)), ("keep", Some(3))]);
    }
}
