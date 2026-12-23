mod integration {
    use std::collections::BTreeMap;

    use persistence_kit::{RowStore, StoragePredicate, TypedValue};
    use shared::EdgeKind;

    use super::super::hide_base_edge::hide_base_edge;
    use super::super::hide_base_reference::hide_base_reference;
    use super::super::recording_rows::RecordingRows;
    use crate::database::keys::{EdgeKey, ReferenceKey};
    use crate::database::query::text_eq::text_eq;
    use crate::database::test_store::{edge, file, node, reference, seeded};
    use crate::database::writes::write_rows::write_rows;
    use crate::StoreBatch;

    #[test]
    fn records_first_state_across_insert_upsert_update_delete() {
        let (_dir, store) = seeded("record-first");
        let inner = store.rows();
        let rows = RecordingRows::new(inner.as_ref(), true);
        let key = EdgeKey::from(&edge("a1", "b1", EdgeKind::Calls, Some(2)));
        let reference = ReferenceKey::from(&reference("a1", "store.get", "a.ts"));
        hide_base_edge(&rows, &key).unwrap();
        hide_base_reference(&rows, &reference).unwrap();
        write_rows(&rows, &StoreBatch {
            files: &[file("a.ts", "new")],
            nodes: &[node("new", "x", "c.ts", 1)],
            ..Default::default()
        }).unwrap();
        rows.update("nodes", BTreeMap::from([("file_path".into(), TypedValue::Text("d.ts".into()))]),
            &text_eq("nodes", "id", "b1")).unwrap();
        rows.delete_sync("nodes", &text_eq("nodes", "id", "new")).unwrap();
        rows.delete("reference_overrides", &text_eq("reference_overrides", "from_node_id", "a1")).unwrap();
        let region = rows.finish();
        assert!(!region.gave_up);
        assert_eq!(region.paths.len(), 4);
        assert_eq!(region.paths["a.ts"].record.as_ref().unwrap().content_hash, "ha");
        assert!(region.paths["b.ts"].has_nodes);
        assert!(!region.paths["c.ts"].has_nodes);
        assert!(!region.paths["d.ts"].has_nodes);
        assert_eq!(region.ids, BTreeMap::from([("b1".into(), true), ("new".into(), false)]));
        assert_eq!(region.edge_keys[&key], (false, true));
        assert!(!region.reference_keys[&reference]);
    }

    #[test]
    fn whole_table_delete_gives_up_only_when_tracking() {
        for track in [true, false] {
            let (_dir, store) = seeded("record-all");
            let inner = store.rows();
            let rows = RecordingRows::new(inner.as_ref(), track);
            assert_eq!(rows.delete("edges", &StoragePredicate::IsTrue).unwrap(), 4);
            let region = rows.finish();
            assert_eq!(region.gave_up, track);
            assert!(region.edge_keys.is_empty());
        }
    }

    #[test]
    fn take_written_tracks_overrides_and_deleted_copies_without_hidden_totals() {
        use std::collections::HashSet;
        use super::super::overlay_fixture_tests::fixture;

        let f = fixture("record-untracked-copies");
        let inner = f.layer.overlay.rows();
        let rows = RecordingRows::new(inner.as_ref(), false);
        let key = EdgeKey::from(&edge("b1", "b2", EdgeKind::Calls, Some(8)));
        hide_base_edge(&rows, &key).unwrap();
        let copy = text_eq("unresolved_refs", "from_node_id", "b1");
        let status = BTreeMap::from([("status".into(), TypedValue::Text("failed".into()))]);
        assert_eq!(rows.update("unresolved_refs", status, &copy).unwrap(), 1);
        let written = rows.take_written();
        assert_eq!(written.edge_keys, HashSet::from([key]));
        assert!(written.from_node_ids.is_empty());
        assert!(written.removed_rows.is_empty());
        assert!(!written.gave_up);
        assert_eq!(rows.delete_sync("unresolved_refs", &copy).unwrap(), 1);
        let written = rows.take_written();
        assert!(written.edge_keys.is_empty());
        assert_eq!(written.removed_rows, HashSet::from([1]));
        assert_eq!(written.from_node_ids, HashSet::from(["b1".into()]));
    }
}
