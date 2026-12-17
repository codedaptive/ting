// codechi:test rit
//! Proves `layered_failed_references_by_full_name_unpaired` keeps a reference no layer's node pairs, hides the
//! overlay's shadowed base rows, and answers in-place rows by base id and overlay rows by layered id.

mod integration {
    use std::collections::{BTreeMap, BTreeSet};

    use ::shared::{EdgeKind, ReferenceKind};

    use super::super::failed_references_base::FailedReferencesBase;
    use super::super::layered_failed_references_named_tests::fixture;
    use crate::ReferenceReads;

    #[test]
    fn zit_by_full_name_unpaired_keeps_orphan_and_layers_ids() {
        let f = fixture("by-full-name-unpaired");
        let names = ["pkg.keep", "pkg.hidden", "pkg.tomb", "pkg.replace", "pkg.copied", "pkg.pending", "pkg.orphan", "pkg.new"];
        let rows = f.layer.layered_failed_references_by_full_name_unpaired(&names).unwrap();
        let ids: BTreeMap<&str, Option<i64>> = rows.iter().map(|r| (r.reference_name.as_str(), r.row_id)).collect();
        assert_eq!(rows.len(), 5);
        assert_eq!(ids.keys().copied().collect::<Vec<_>>(), ["pkg.copied", "pkg.keep", "pkg.new", "pkg.orphan", "pkg.replace"]);
        let base: BTreeMap<String, Option<i64>> = f.layer.base.failed_references_by_full_name_unpaired(&["pkg.orphan", "pkg.replace"]).unwrap()
            .into_iter().map(|r| (r.reference_name, r.row_id)).collect();
        let calls = [ReferenceKind::Edge(EdgeKind::Calls)];
        let copied = ReferenceReads::references_from(&*f.layer.base, "b", &calls).unwrap()
            .into_iter().find(|r| r.reference_name == "pkg.copied").unwrap().row_id;
        let base_ids = [("pkg.keep", Some(f.base_id)), ("pkg.orphan", base["pkg.orphan"]), ("pkg.replace", base["pkg.replace"]), ("pkg.copied", copied)];
        for (name, expected) in base_ids {
            assert!(expected.unwrap() < 1 << 40, "{name}");
            assert_eq!(ids[name], expected, "{name}");
        }
        let new_rowid = f.layer.overlay.failed_references_by_full_name(&["pkg.new"]).unwrap()[0].row_id.unwrap();
        assert_eq!(ids["pkg.new"], Some((1 << 40) | new_rowid));
        let paired: BTreeSet<(String, Option<i64>)> = f.layer.layered_failed_references_with_full_name(&names).unwrap()
            .into_iter().map(|(r, _)| (r.reference_name, r.row_id)).collect();
        let unpaired: BTreeSet<(String, Option<i64>)> = rows.into_iter().map(|r| (r.reference_name, r.row_id)).collect();
        assert_eq!(unpaired.difference(&paired).cloned().collect::<Vec<_>>(), [("pkg.orphan".to_owned(), base["pkg.orphan"])]);
    }
}
