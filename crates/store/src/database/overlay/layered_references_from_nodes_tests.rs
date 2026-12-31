// codechi:test zit
mod integration {
    use shared::{EdgeKind, ReferenceKind};

    use super::super::base_references_from_nodes::BaseReferencesFromNodes;
    use super::super::overlay_fixture_tests::fixture;
    use crate::ReferenceReads;

    #[test]
    fn zit_batch_matches_single_reads_including_in_place_copies() {
        let f = fixture("batch-layered-references");
        let ids = ["old-a", "new-a", "missing", "b2", "b1", "b2"];
        for kinds in [&[][..], &[ReferenceKind::Edge(EdgeKind::Calls)][..]] {
            let expected: Vec<_> = ["b1", "b2", "missing", "new-a", "old-a"]
                .into_iter()
                .flat_map(|id| f.layer.references_from(id, kinds).unwrap())
                .collect();
            let rows = f.layer.references_from_nodes_base(&ids, kinds).unwrap();
            assert_eq!(rows, expected);
            if !kinds.is_empty() {
                assert_eq!(rows[0].row_id, Some(2));
                assert_eq!(rows[0].candidates, Some(vec!["replacement".into()]));
            }
        }
    }
}
