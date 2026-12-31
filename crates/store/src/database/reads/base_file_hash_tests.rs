// codechi:test zit
mod integration {
    use crate::database::test_store::{file, writer};
    use crate::{LayeredStore, StoreBatch};

    #[test]
    fn zit_base_file_hash_ignores_layer_changes() {
        let (dir, base) = writer("base-file-hash");
        base.write_batch(&StoreBatch {
            files: &[file("p", "hash-p")],
            ..Default::default()
        }).unwrap();
        assert_eq!(base.base_file_hash("p").unwrap().as_deref(), Some("hash-p"));
        assert_eq!(base.base_file_hash("missing").unwrap(), None);

        base.write_batch(&StoreBatch {
            files: &[file("p", "base-p")],
            ..Default::default()
        }).unwrap();
        let handle = LayeredStore::create(&dir.join("overlay.db"), Box::new(base))
            .unwrap()
            .into_store();
        handle.write_batch(&StoreBatch {
            files: &[file("p", "layer-p"), file("q", "layer-q")],
            ..Default::default()
        }).unwrap();
        assert_eq!(handle.file_by_path("p").unwrap().unwrap().content_hash, "layer-p");
        assert_eq!(handle.base_file_hash("p").unwrap().as_deref(), Some("base-p"));
        assert_eq!(handle.base_file_hash("q").unwrap(), None);

        handle.delete_file_rows("p").unwrap();
        assert_eq!(handle.file_by_path("p").unwrap(), None);
        assert_eq!(handle.base_file_hash("p").unwrap().as_deref(), Some("base-p"));
    }
}
