// codechi:test zit
mod integration {
    use ::shared::EdgeKind;
    use crate::database::test_store::{edge, seeded};
    use crate::database::{Store, StoreError};
    use crate::{EdgeKey, HideCauses};

    #[test]
    fn zit_deletes_absent_coordinates_like_row_id_and_counts_repeated_and_unknown_keys_once() {
        let (_a, by_id) = seeded("edge-key-id");
        let (_b, by_key) = seeded("edge-key-key");
        let found = by_id.resolution_edges_by_target_name(&["Beta"], 500, None).unwrap();
        assert_eq!(found.len(), 1);
        let key = EdgeKey::from(&edge("b1", "a2", EdgeKind::Calls, None));
        let unknown = EdgeKey::from(&edge("missing", "a2", EdgeKind::Calls, None));
        let before_id = by_id.content_revision().unwrap();
        let before_key = by_key.content_revision().unwrap();
        let removed_id = by_id.delete_edges_by_id(&[found[0].edge_id, found[0].edge_id, 999_999], &HideCauses::new()).unwrap();
        let removed_key = by_key.delete_edges_by_key(&[key.clone(), key, unknown], &HideCauses::new()).unwrap();
        assert_eq!((removed_id, removed_key), (1, 1));
        assert_eq!(by_key.edges_out("b1", &[]).unwrap(), Vec::new());
        assert_eq!(by_key.edges_out("a1", &[]).unwrap(), by_id.edges_out("a1", &[]).unwrap());
        assert_eq!(by_key.edges_out("a2", &[]).unwrap(), by_id.edges_out("a2", &[]).unwrap());
        assert_eq!(by_key.edges_out("b1", &[]).unwrap(), by_id.edges_out("b1", &[]).unwrap());
        assert_eq!(by_key.counts().unwrap().edges, 3);
        assert!(by_id.content_revision().unwrap() > before_id);
        assert!(by_key.content_revision().unwrap() > before_key);
    }

    #[test]
    fn zit_unknown_and_empty_keys_leave_content_revision_unchanged_like_row_ids() {
        let (_a, by_id) = seeded("edge-key-id-none");
        let (_b, by_key) = seeded("edge-key-none");
        let a = by_id.content_revision().unwrap();
        let b = by_key.content_revision().unwrap();
        assert_eq!(by_id.delete_edges_by_id(&[999_999], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_key.delete_edges_by_key(&[EdgeKey::from(&edge("x", "y", EdgeKind::Calls, None))], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_id.delete_edges_by_id(&[], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_key.delete_edges_by_key(&[], &HideCauses::new()).unwrap(), 0);
        assert_eq!(by_id.content_revision().unwrap(), a);
        assert_eq!(by_key.content_revision().unwrap(), b);
        assert_eq!(by_key.counts().unwrap().edges, 4);
    }

    #[test]
    fn zit_reader_refuses_deletion() {
        let (dir, writer) = seeded("edge-key-reader");
        writer.close().unwrap();
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        let key = EdgeKey::from(&edge("b1", "a2", EdgeKind::Calls, None));
        assert!(matches!(reader.delete_edges_by_key(&[key], &HideCauses::new()), Err(StoreError::ReadOnly)));
    }
}
