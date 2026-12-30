// codechi:test zit
mod integration {
    use ::shared::EdgeKind;
    use crate::database::test_store::{edge, reference, seeded};
    use crate::database::{Store, StoreError};
    use crate::{EdgeKey, HideCauses};

    #[test]
    fn zit_replaces_the_same_edge_as_row_id_and_stores_reference_pending_without_its_row_id() {
        let (_a, by_id) = seeded("replace-key-id");
        let (_b, by_key) = seeded("replace-key-key");
        let found = by_id.resolution_edges_by_target_name(&["Beta"], 500, None).unwrap();
        assert_eq!(found.len(), 1);
        let mut back = reference("b1", "Beta", "b.ts");
        back.row_id = Some(999_999);
        let a = by_id.content_revision().unwrap();
        let b = by_key.content_revision().unwrap();
        assert_eq!(by_id.replace_edges_with_references(&[found[0].edge_id], &[back.clone()], &HideCauses::new()).unwrap(), 1);
        assert_eq!(by_key.replace_edges_by_key_with_references(&[EdgeKey::from(&edge("b1", "a2", EdgeKind::Calls, None))], &[back], &HideCauses::new()).unwrap(), 1);
        for source in ["a1", "a2", "b1"] {
            assert_eq!(by_key.edges_out(source, &[]).unwrap(), by_id.edges_out(source, &[]).unwrap());
        }
        assert_eq!(by_key.counts().unwrap().edges, 3);
        let pending = by_key.pending_references_after(0, 10, None).unwrap();
        assert_eq!(pending.len(), 2);
        assert_eq!(pending, by_id.pending_references_after(0, 10, None).unwrap());
        let inserted = pending.iter().find(|r| r.reference_name == "Beta").unwrap();
        assert_eq!(inserted.from_node_id, "b1");
        assert_ne!(inserted.row_id, Some(999_999));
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
    fn zit_unknown_and_empty_keys_with_no_references_leave_content_unchanged_like_row_ids() {
        let (_a, by_id) = seeded("replace-key-id-none");
        let (_b, by_key) = seeded("replace-key-none");
        let a = by_id.content_revision().unwrap();
        let b = by_key.content_revision().unwrap();
        assert_eq!(by_id.replace_edges_with_references(&[999_999], &[], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_key.replace_edges_by_key_with_references(&[EdgeKey::from(&edge("missing", "a2", EdgeKind::Calls, None))], &[], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_id.replace_edges_with_references(&[], &[], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_key.replace_edges_by_key_with_references(&[], &[], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_id.content_revision().unwrap(), a);
        assert_eq!(by_key.content_revision().unwrap(), b);
        assert_eq!(by_key.counts().unwrap().edges, 4);
    }

    #[test]
    fn zit_reader_refuses_replacement() {
        let (dir, writer) = seeded("replace-key-reader");
        writer.close().unwrap();
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        assert!(matches!(reader.replace_edges_by_key_with_references(&[EdgeKey::from(&edge("b1", "a2", EdgeKind::Calls, None))], &[reference("b1", "Beta", "b.ts")], &HideCauses::new()), Err(StoreError::ReadOnly)));
    }
}
