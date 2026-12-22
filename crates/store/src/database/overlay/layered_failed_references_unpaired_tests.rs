// codechi:test zit
mod integration {
    use super::super::layered_failed_references_named_tests::fixture;
    use crate::database::test_store::{file, reference, writer};
    use crate::{FileWrites, LayeredStore, ReferenceKey, StoreBatch};

    #[test]
    fn zit_middle_held_path_hides_no_source_base_rows_at_depth_two() {
        let (dir, base) = writer("failed-unpaired-middle-held-orphan");
        let refs = [reference("missing", "orphan", "gone.ts"), reference("other", "visible", "kept.ts")];
        base.write_batch(&StoreBatch { references: &refs, files: &[file("gone.ts", "gone")], ..Default::default() }).unwrap();
        base.park_references_by_key(&refs.iter().map(ReferenceKey::from).collect::<Vec<_>>()).unwrap();
        let middle = LayeredStore::create(&dir.join("middle.db"), Box::new(base)).unwrap();
        FileWrites::delete_file_rows(&middle, "gone.ts").unwrap();
        assert!(middle.write_shadow().unwrap().hides_content("gone.ts"));
        let rows = middle.layered_failed_references_unpaired().unwrap();
        assert_eq!(rows.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["visible"]);
        let top = LayeredStore::create(&dir.join("top.db"), Box::new(middle)).unwrap();
        let rows = super::super::parked_base_references::parked_base_references(&*top.base, &top.write_shadow().unwrap()).unwrap();
        assert_eq!(rows.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["visible"]);
    }

    #[test]
    fn zit_unpaired_keeps_missing_sources_skips_hidden_rows_and_maps_ids() {
        let f = fixture("failed-unpaired");
        let rows = f.layer.layered_failed_references_unpaired().unwrap();
        assert_eq!(
            rows.iter().map(|r| (r.reference_name.as_str(), r.row_id)).collect::<Vec<_>>(),
            [
                ("pkg.keep", Some(1)),
                ("pkg.orphan", Some(7)),
                ("pkg.replace", Some(4)),
                ("pkg.new", Some((1 << 40) | 2)),
                ("pkg.copied", Some(5)),
            ],
        );
    }
}
