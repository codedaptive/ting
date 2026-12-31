// codechi:test rit
mod integration {
    use shared::{EdgeKind, ReferenceKind, UnresolvedReference};
    use super::super::overlay_fixture_tests::fixture;
    use crate::ReferenceReads;

    fn without_ids(mut rows: Vec<UnresolvedReference>) -> Vec<UnresolvedReference> {
        for row in &mut rows { row.row_id = None; }
        rows
    }

    #[test]
    fn zit_references_from_hide_old_rows_and_include_replacement() {
        let f = fixture("merged-references-from");
        for id in ["old-a", "b1", "b2", "new-a", "missing"] {
            for kinds in [&[][..], &[ReferenceKind::Edge(EdgeKind::Calls)][..]] {
                assert_eq!(without_ids(f.layer.references_from(id, kinds).unwrap()), without_ids(f.oracle.references_from(id, kinds).unwrap()));
            }
        }
        let rows = f.layer.references_from("b1", &[ReferenceKind::Edge(EdgeKind::Calls)]).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].candidates, Some(vec!["replacement".into()]));
    }

    #[test]
    fn zit_pending_reference_pages_preserve_base_ids_and_encode_overlay_ids() {
        let f = fixture("merged-reference-pages");
        let base = f.layer.base.pending_references_after(0, 100, None).unwrap();
        let base_keep = base.iter().find(|r| r.reference_name == "keep").unwrap().row_id.unwrap();
        let mut after = 0;
        let mut all = Vec::new();
        loop {
            let page = f.layer.pending_references_after(after, 1, None).unwrap();
            if page.is_empty() { break; }
            assert_eq!(page.len(), 1);
            let id = page[0].row_id.unwrap();
            assert!(id > after);
            after = id;
            all.extend(page);
        }
        assert_eq!(all.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["replace", "keep", "new"]);
        let base_replace = base.iter().find(|r| r.reference_name == "replace").unwrap().row_id.unwrap();
        assert_eq!(all[0].row_id, Some(base_replace), "an overridden key's replacement answers at the base row's position");
        assert_eq!(all[1].row_id, Some(base_keep));
        assert!(all[2].row_id.unwrap() >= (1_i64 << 40));
        assert_eq!(without_ids(all), without_ids(f.oracle.pending_references_after(0, 100, None).unwrap()));
    }

    #[test]
    fn zit_pending_reference_filters_match_the_oracle() {
        let f = fixture("merged-reference-filters");
        for filter in [None, Some(true), Some(false)] {
            assert_eq!(without_ids(f.layer.pending_references_after(0, 100, filter).unwrap()), without_ids(f.oracle.pending_references_after(0, 100, filter).unwrap()));
        }
    }
}
