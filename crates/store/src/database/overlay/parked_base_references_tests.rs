// codechi:test zit
mod integration {
    use super::super::parked_base_references::parked_base_references;
    use crate::database::test_store::{file, node, reference, writer};
    use crate::{FileWrites, LayeredStore, ReferenceKey, StoreBatch};

    #[test]
    fn zit_answers_the_visible_parked_rows_only() {
        let (dir, base) = writer("parked-base-references");
        let nodes = [node("a", "alpha", "a.ts", 1), node("b", "beta", "b.ts", 1)];
        let refs = [reference("a", "pending", "a.ts"), reference("a", "parked", "a.ts"), reference("b", "gone", "b.ts")];
        let files = [file("a.ts", "a"), file("b.ts", "b")];
        base.write_batch(&StoreBatch { nodes: &nodes, references: &refs, files: &files, ..Default::default() }).unwrap();
        base.park_references_by_key(&[ReferenceKey::from(&refs[1]), ReferenceKey::from(&refs[2])]).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        FileWrites::delete_file_rows(&layer, "b.ts").unwrap();
        let shadow = layer.write_shadow().unwrap();
        let parked = parked_base_references(&*layer.base, &shadow).unwrap();
        assert_eq!(parked.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["parked"]);
        assert!(parked[0].row_id.is_some());
    }

    #[test]
    fn zit_held_path_hides_parked_base_rows_without_source_nodes() {
        let (dir, base) = writer("parked-base-held-orphan");
        let refs = [reference("missing", "orphan", "gone.ts"), reference("other", "visible", "kept.ts")];
        base.write_batch(&StoreBatch { references: &refs, files: &[file("gone.ts", "gone")], ..Default::default() }).unwrap();
        base.park_references_by_key(&refs.iter().map(ReferenceKey::from).collect::<Vec<_>>()).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        FileWrites::delete_file_rows(&layer, "gone.ts").unwrap();
        let shadow = layer.write_shadow().unwrap();
        assert!(shadow.hides_content("gone.ts"));
        let parked = parked_base_references(&*layer.base, &shadow).unwrap();
        assert_eq!(parked.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["visible"]);
        drop(shadow);
        assert!(!layer.copy_parked_base_references(|_| true, None).unwrap());
        let copied = layer.overlay.failed_references_in_files(&["gone.ts".into(), "kept.ts".into()]).unwrap();
        assert_eq!(copied.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["visible"]);
    }

    #[test]
    fn zit_parked_base_row_needs_no_source_node() {
        let (dir, base) = writer("parked-base-orphan");
        let refs = [reference("missing", "orphan", "missing.ts")];
        base.write_batch(&StoreBatch { references: &refs, ..Default::default() }).unwrap();
        base.park_references_by_key(&[ReferenceKey::from(&refs[0])]).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        let parked = parked_base_references(&*layer.base, &layer.write_shadow().unwrap()).unwrap();
        assert_eq!(parked.iter().map(|r| r.reference_name.as_str()).collect::<Vec<_>>(), ["orphan"]);
    }
}
