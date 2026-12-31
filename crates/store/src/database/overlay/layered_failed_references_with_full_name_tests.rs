// codechi:test zit
use super::layered_failed_references_named_tests::fixture;

mod integration {
    use super::*;
    use super::super::layered_failed_references_named_tests::{orphan_stores, without_ids};
    use crate::database::test_store::node;
    use crate::{LayeredStore, StoreBatch};

    #[test]
    fn zit_full_name_pairs_base_reference_with_overlay_only_node() {
        let (dir, base, oracle, base_id) = orphan_stores("full-name-overlay-node");
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        layer.overlay.write_batch(&StoreBatch { nodes: &[node("ghost", "ghost", "ghost.ts", 1)], ..Default::default() }).unwrap();
        let expected = oracle.failed_references_with_full_name(&["pkg.orphan"]).unwrap();
        assert_eq!(expected.len(), 1);
        assert_eq!(expected[0].1.id, "ghost");
        let rows = layer.into_store().failed_references_with_full_name(&["pkg.orphan"]).unwrap();
        assert_eq!(without_ids(rows.clone()), without_ids(expected));
        assert_eq!(rows[0].0.row_id, Some(base_id));
    }

    #[test]
    fn zit_full_name_handle_reads_merged_failed_references() {
        let f = fixture("full-name-merged");
        let handle = f.layer.into_store();
        for (name, expected_ids) in [
            ("pkg.new", vec![handle.failed_references_named(&["new"]).unwrap()[0].0.row_id]),
            ("pkg.replace", vec![handle.failed_references_named(&["replace"]).unwrap()[0].0.row_id]),
            ("pkg.hidden", vec![]),
            ("pkg.tomb", vec![]),
            ("pkg.keep", vec![Some(f.base_id)]),
        ] {
            let ids: Vec<_> = handle.failed_references_with_full_name(&[name]).unwrap()
                .into_iter().map(|(reference, _)| reference.row_id).collect();
            assert_eq!(ids, expected_ids, "{name}");
        }

        let names = ["pkg.replace", "pkg.orphan", "pkg.hidden", "pkg.tomb", "pkg.pending", "pkg.new", "pkg.keep", "pkg.copied"];
        let without_ids = |mut rows: Vec<(shared::UnresolvedReference, shared::Node)>| {
            for (reference, _) in &mut rows { reference.row_id = None; }
            rows
        };
        assert_eq!(
            without_ids(handle.failed_references_with_full_name(&names).unwrap()),
            without_ids(f.oracle.failed_references_with_full_name(&names).unwrap()),
        );
    }
}
