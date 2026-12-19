// codechi:test zit
mod integration {
    use shared::Language;
    use crate::database::test_store::{file, writer};
    use crate::{CountReads, LayeredStore, StoreBatch};

    #[test]
    fn zit_overlay_write_refreshes_parsed_counts() {
        let (dir, base) = writer("parsed-counts-refresh");
        base.write_batch(&StoreBatch { files: &[file("a.ts", "old")], ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        assert_eq!(layer.parsed_file_counts().unwrap(), [(Language::Typescript, 1, 0)]);
        let mut parsed = file("a.ts", "new");
        parsed.node_count = 2;
        layer.overlay.write_batch(&StoreBatch { files: &[parsed], ..Default::default() }).unwrap();
        assert_eq!(layer.parsed_file_counts().unwrap(), [(Language::Typescript, 1, 1)]);
    }
}
