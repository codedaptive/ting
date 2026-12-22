// codechi:test zit
mod integration {
    use std::collections::BTreeSet;

    use persistence_kit::TypedValue::Text;

    use crate::database::test_store::{file, reference, writer};
    use crate::{FileWrites, LayeredStore, ReferenceKey, StoreBatch};

    #[test]
    fn zit_by_file_requeue_skips_no_source_base_rows_on_held_paths() {
        let (dir, base) = writer("requeue-files-held-orphan");
        let refs = [reference("missing", "orphan", "gone.ts"), reference("other", "visible", "kept.ts")];
        base.write_batch(&StoreBatch { references: &refs, files: &[file("gone.ts", "gone")], ..Default::default() }).unwrap();
        base.park_references_by_key(&refs.iter().map(ReferenceKey::from).collect::<Vec<_>>()).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        FileWrites::delete_file_rows(&layer, "gone.ts").unwrap();
        assert!(layer.write_shadow().unwrap().hides_content("gone.ts"));

        let result = layer.layered_requeue_parked_references_in_files(&["gone.ts".into(), "kept.ts".into()], None).unwrap();
        assert_eq!(result.value, (1, BTreeSet::from(["kept.ts".to_string()])));
        let rows = layer.overlay.rows();
        let rows = rows.query_projected("unresolved_refs", &["reference_name"], None, &[], None, None).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("reference_name"), Some(&Text("visible".into())));
    }
}
