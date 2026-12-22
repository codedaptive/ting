// codechi:test zit
mod integration {
    use crate::database::test_store::{file, reference, writer};
    use crate::{FileWrites, LayeredStore, ReferenceKey, StoreBatch};

    #[test]
    fn zit_held_path_hides_failed_base_rows_without_source_nodes() {
        let (dir, base) = writer("failed-files-held-orphan");
        let refs = [reference("missing", "orphan", "gone.ts"), reference("other", "visible", "kept.ts")];
        base.write_batch(&StoreBatch { references: &refs, files: &[file("gone.ts", "gone")], ..Default::default() }).unwrap();
        base.park_references_by_key(&refs.iter().map(ReferenceKey::from).collect::<Vec<_>>()).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        FileWrites::delete_file_rows(&layer, "gone.ts").unwrap();
        assert!(layer.write_shadow().unwrap().hides_content("gone.ts"));
        let rows = layer.layered_failed_references_in_files_unpaired(&["gone.ts".into(), "kept.ts".into()]).unwrap();
        assert_eq!(rows.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["visible"]);
    }
}
