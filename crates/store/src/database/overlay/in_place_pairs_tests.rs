// codechi:test zit
mod integration {
    use std::collections::HashMap;

    use persistence_kit::{Column, StoragePredicate, TypedValue};

    use super::super::copy_base_references::copy_base_references;
    use super::super::in_place_pairs::in_place_pairs;
    use super::super::visible_base_references::visible_base_references;
    use crate::database::test_store::{node, reference, writer};
    use crate::database::writes::reference_values::reference_values;
    use crate::{LayeredStore, ReferenceKey, StoreBatch, StoreError};

    #[test]
    fn zit_pairs_each_copy_with_the_base_row_at_its_ordinal_and_leaves_own_rows_and_deleted_copies_out() {
        let (dir, base) = writer("in-place-pairs");
        let twin = reference("a", "util.get", "a.ts");
        let other = reference("a", "util.put", "a.ts");
        let refs = [twin.clone(), other.clone(), twin.clone()];
        base.write_batch(&StoreBatch { nodes: &[node("a", "alpha", "a.ts", 1)], references: &refs, ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let shadow = layer.write_shadow().unwrap();
        let key = ReferenceKey::from(&twin);
        let (copied, other_pairs, after_delete) = layer
            .overlay
            .write_transaction(|rows| {
                rows.insert("unresolved_refs", reference_values(&twin)?).map_err(StoreError::Kit)?;
                copy_base_references(rows, &visible_base_references(&*layer.base, &shadow, &key)?, |_| false, |_| std::collections::BTreeSet::from([crate::layer_file::OverrideCause::Name("get".into())]))?;
                let copied = in_place_pairs(rows, &*layer.base, &shadow, &key, &mut HashMap::new())?;
                let other_pairs =
                    in_place_pairs(rows, &*layer.base, &shadow, &ReferenceKey::from(&other), &mut HashMap::new())?;
                let first_copy = StoragePredicate::Eq(Column::new("unresolved_refs", "id"), TypedValue::Int(2));
                rows.delete("unresolved_refs", &first_copy).map_err(StoreError::Kit)?;
                Ok((copied, other_pairs, in_place_pairs(rows, &*layer.base, &shadow, &key, &mut HashMap::new())?))
            })
            .unwrap();
        assert_eq!(copied, [(2, 1), (3, 3)]);
        assert!(other_pairs.is_empty());
        // Deleting the copy of base row 1 leaves the copy of base row 3 answering as 3, not shifted to 1.
        assert_eq!(after_delete, [(3, 3)]);
    }
}
