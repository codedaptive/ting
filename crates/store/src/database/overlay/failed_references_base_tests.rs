// codechi:test rit
//! Proves both `FailedReferencesBase` impls on their layered arms: the overlay write handle answers as its stack, and
//! a depth-two stack answers the base's unpaired orphan by its base id, or not at all once the middle overlay hides
//! it, and the top overlay's row by its layered id.

mod integration {
    use ::shared::UnresolvedReference;

    use super::super::failed_references_base::FailedReferencesBase;
    use super::super::layered_failed_references_named_tests::{fixture, orphan_stores};
    use crate::database::test_store::{file, reference};
    use crate::{LayeredStore, ReferenceKey, ReferenceWrites, StoreBatch, StoreError};

    type Read = fn(&LayeredStore, &[&str]) -> Result<Vec<UnresolvedReference>, StoreError>;

    fn sorted(mut rows: Vec<UnresolvedReference>) -> Vec<(String, Option<i64>)> {
        rows.sort_by(|a, b| (&a.reference_name, a.row_id).cmp(&(&b.reference_name, b.row_id)));
        rows.into_iter().map(|r| (r.reference_name, r.row_id)).collect()
    }

    fn methods() -> [(Read, [&'static str; 2]); 2] {
        [
            (<LayeredStore as FailedReferencesBase>::failed_references_by_tail_unpaired, ["orphan", "fresh"]),
            (<LayeredStore as FailedReferencesBase>::failed_references_by_full_name_unpaired, ["pkg.orphan", "pkg.fresh"]),
        ]
    }

    #[test]
    fn zit_write_handle_answers_as_its_layered_store() {
        let f = fixture("base-trait-write-handle");
        let tails = ["keep", "hidden", "tomb", "replace", "copied", "pending", "orphan", "new"];
        let names = tails.map(|t| format!("pkg.{t}"));
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        let layered_tail = sorted(FailedReferencesBase::failed_references_by_tail_unpaired(&f.layer, &tails).unwrap());
        let layered_full = sorted(FailedReferencesBase::failed_references_by_full_name_unpaired(&f.layer, &names).unwrap());
        assert_eq!(layered_tail.len(), 5);
        assert_eq!(layered_full, layered_tail);
        let store = f.layer.into_store();
        assert_eq!(sorted(FailedReferencesBase::failed_references_by_tail_unpaired(&store, &tails).unwrap()), layered_tail);
        assert_eq!(sorted(FailedReferencesBase::failed_references_by_full_name_unpaired(&store, &names).unwrap()), layered_full);
    }

    #[test]
    fn zit_depth_two_answers_base_orphan_unless_hidden_and_top_overlay_row() {
        for hide in [false, true] {
            let (dir, base, _, base_id) = orphan_stores(&format!("base-trait-depth-two-{hide}"));
            let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
            if hide {
                ReferenceWrites::delete_references_by_key(&middle, &[ReferenceKey::from(&reference("ghost", "pkg.orphan", "ghost.ts"))]).unwrap();
            }
            let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
            let fresh = reference("fresh", "pkg.fresh", "fresh.ts");
            top.overlay.write_batch(&StoreBatch { references: &[fresh.clone()], files: &[file("fresh.ts", "fresh")], ..Default::default() }).unwrap();
            top.overlay.park_references_by_key(&[ReferenceKey::from(&fresh)]).unwrap();
            let fresh_rowid = top.overlay.failed_references_by_tail(&["fresh"]).unwrap()[0].row_id.unwrap();
            let mut expected = vec![("pkg.fresh".to_owned(), Some((2 << 40) | fresh_rowid))];
            if !hide {
                expected.push(("pkg.orphan".to_owned(), Some(base_id)));
            }
            for (read, args) in methods() {
                assert_eq!(sorted(read(&top, &args).unwrap()), expected, "hide {hide}, {args:?}");
            }
        }
    }
}
