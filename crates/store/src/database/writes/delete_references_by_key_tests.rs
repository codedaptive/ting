// codechi:test zit
mod integration {
    use crate::database::test_store::{reference, writer};
    use crate::database::{Store, StoreBatch, StoreError};
    use crate::{HideCauses, ReferenceKey};

    #[test]
    fn zit_deletes_all_duplicate_rows_but_not_the_sibling_like_row_ids() {
        let (_a, by_id) = writer("ref-key-id");
        let (_b, by_key) = writer("ref-key-delete");
        let first = reference("a", "util.greet", "a.ts");
        let mut sibling = first.clone();
        sibling.line = 2;
        let refs = [first.clone(), first.clone(), sibling];
        for store in [&by_id, &by_key] {
            store.write_batch(&StoreBatch { references: &refs, ..StoreBatch::default() }).unwrap();
        }
        let pending = by_id.pending_references_after(0, 10, None).unwrap();
        assert_eq!(pending.len(), 3);
        let ids = [pending[0].row_id.unwrap(), pending[1].row_id.unwrap()];
        let a = by_id.content_revision().unwrap();
        let b = by_key.content_revision().unwrap();
        let key = ReferenceKey::from(&first);
        assert_eq!(by_id.delete_references_by_row_id(&ids, &HideCauses::new()).unwrap(), 2);
        assert_eq!(by_key.delete_references_by_key(&[key.clone(), key], &HideCauses::new()).unwrap(), 2);
        let remaining = by_key.pending_references_after(0, 10, None).unwrap();
        assert_eq!(remaining.len(), 1);
        assert_eq!(remaining[0].line, 2);
        assert_eq!(remaining, by_id.pending_references_after(0, 10, None).unwrap());
        let columns = ["status", "name_tail", "module_parked"];
        let key_rows = by_key.rows().query_projected("unresolved_refs", &columns, None, &[], None, None).unwrap();
        let id_rows = by_id.rows().query_projected("unresolved_refs", &columns, None, &[], None, None).unwrap();
        let key_values: Vec<_> = key_rows.iter().map(|r| (r.get("status").cloned(), r.get("name_tail").cloned(), r.get("module_parked").cloned())).collect();
        let id_values: Vec<_> = id_rows.iter().map(|r| (r.get("status").cloned(), r.get("name_tail").cloned(), r.get("module_parked").cloned())).collect();
        assert_eq!(key_values, id_values);
        assert!(by_id.content_revision().unwrap() > a);
        assert!(by_key.content_revision().unwrap() > b);
    }

    #[test]
    fn zit_unknown_and_empty_keys_leave_content_unchanged_like_row_ids() {
        let (_a, by_id) = writer("ref-key-id-none");
        let (_b, by_key) = writer("ref-key-none");
        let refs = [reference("a", "x", "a.ts")];
        for store in [&by_id, &by_key] {
            store.write_batch(&StoreBatch { references: &refs, ..StoreBatch::default() }).unwrap();
        }
        let a = by_id.content_revision().unwrap();
        let b = by_key.content_revision().unwrap();
        assert_eq!(by_id.delete_references_by_row_id(&[999_999], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_key.delete_references_by_key(&[ReferenceKey::from(&reference("a", "unknown", "a.ts"))], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_id.delete_references_by_row_id(&[], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_key.delete_references_by_key(&[], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_id.content_revision().unwrap(), a);
        assert_eq!(by_key.content_revision().unwrap(), b);
        assert_eq!(by_key.pending_references_after(0, 10, None).unwrap().len(), 1);
    }

    #[test]
    fn zit_reader_refuses_deletion() {
        let (dir, writer) = writer("ref-key-reader");
        writer.close().unwrap();
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        assert!(matches!(reader.delete_references_by_key(&[ReferenceKey::from(&reference("a", "x", "a.ts"))], &HideCauses::new()), Err(StoreError::ReadOnly)));
    }
}
