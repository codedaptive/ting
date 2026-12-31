// codechi:test rit
mod integration {
    use ::shared::{EdgeKind, ReferenceKind};
    use persistence_kit::TypedValue::{Int, Text};
    use crate::database::test_store::{reference, writer};
    use crate::database::{Store, StoreBatch, StoreError};
    use crate::{HideCauses, ReferenceKey};

    #[test]
    fn zit_parks_duplicates_and_tails_like_row_ids_without_parking_sibling() {
        let (_a, by_id) = writer("park-key-id");
        let (_b, by_key) = writer("park-key-key");
        let mut module = reference("a", "lazy-import:./pages/Team", "a.ts");
        module.reference_kind = ReferenceKind::Edge(EdgeKind::References);
        let mut sibling = module.clone();
        sibling.line = 2;
        let normal = reference("a", "util.greet", "a.ts");
        let refs = [module.clone(), module.clone(), sibling, normal.clone()];
        for store in [&by_id, &by_key] {
            store.write_batch(&StoreBatch { references: &refs, ..StoreBatch::default() }).unwrap();
        }
        let pending = by_id.pending_references_after(0, 10, None).unwrap();
        assert_eq!(pending.len(), 4);
        let selected = [pending[0].clone(), pending[1].clone(), pending[3].clone()];
        let a = by_id.content_revision().unwrap();
        let b = by_key.content_revision().unwrap();
        assert_eq!(by_id.park_references(&selected, &HideCauses::new()).unwrap(), 3);
        assert_eq!(by_key.park_references_by_key(&[ReferenceKey::from(&module), ReferenceKey::from(&normal)], &HideCauses::new()).unwrap(), 3);
        let left = by_key.pending_references_after(0, 10, None).unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left[0].line, 2);
        assert_eq!(left, by_id.pending_references_after(0, 10, None).unwrap());
        let columns = ["status", "name_tail", "module_parked"];
        let rows = by_key.rows().query_projected("unresolved_refs", &columns, None, &[], None, None).unwrap();
        let id_rows = by_id.rows().query_projected("unresolved_refs", &columns, None, &[], None, None).unwrap();
        let key_values: Vec<_> = rows.iter().map(|r| (r.get("status").cloned(), r.get("name_tail").cloned(), r.get("module_parked").cloned())).collect();
        let id_values: Vec<_> = id_rows.iter().map(|r| (r.get("status").cloned(), r.get("name_tail").cloned(), r.get("module_parked").cloned())).collect();
        assert_eq!(key_values, id_values);
        let module_rows = rows.iter().filter(|r| r.get("name_tail") == Some(&Text("module:Team".into()))).collect::<Vec<_>>();
        assert_eq!(module_rows.len(), 2);
        for row in module_rows {
            assert_eq!(row.get("status"), Some(&Text("failed".into())));
            assert_eq!(row.get("module_parked"), Some(&Int(1)));
        }
        let normal_row = rows.iter().find(|r| r.get("name_tail") == Some(&Text("greet".into()))).unwrap();
        assert_eq!(normal_row.get("status"), Some(&Text("failed".into())));
        assert_eq!(normal_row.get("module_parked"), Some(&Int(0)));
        assert!(by_id.content_revision().unwrap() > a);
        assert!(by_key.content_revision().unwrap() > b);
    }

    #[test]
    fn zit_unknown_and_empty_keys_leave_content_unchanged_like_row_ids() {
        let (_a, by_id) = writer("park-key-id-none");
        let (_b, by_key) = writer("park-key-none");
        let refs = [reference("a", "x", "a.ts")];
        for store in [&by_id, &by_key] {
            store.write_batch(&StoreBatch { references: &refs, ..StoreBatch::default() }).unwrap();
        }
        let a = by_id.content_revision().unwrap();
        let b = by_key.content_revision().unwrap();
        let mut missing = reference("a", "missing", "a.ts");
        missing.row_id = Some(999_999);
        assert_eq!(by_id.park_references(&[missing.clone()], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_key.park_references_by_key(&[ReferenceKey::from(&missing)], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_id.park_references(&[], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_key.park_references_by_key(&[], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_id.content_revision().unwrap(), a);
        assert_eq!(by_key.content_revision().unwrap(), b);
        assert_eq!(by_key.pending_references_after(0, 10, None).unwrap().len(), 1);
    }

    #[test]
    fn zit_reader_refuses_parking() {
        let (dir, writer) = writer("park-key-reader");
        writer.close().unwrap();
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        assert!(matches!(reader.park_references_by_key(&[ReferenceKey::from(&reference("a", "x", "a.ts"))], &HideCauses::new()), Err(StoreError::ReadOnly)));
    }
}
