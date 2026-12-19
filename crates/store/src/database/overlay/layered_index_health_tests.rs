// codechi:test zit
mod integration {
    use shared::{IndexHealth, MissingSymbols};

    use crate::database::reads::index_health_tests::health_cases;
    use crate::database::test_store::{file, writer};
    use crate::{LayeredStore, StoreBatch};

    #[test]
    fn zit_status_reads_layered_index_health() {
        let (dir, base) = writer("layered-index-health");
        let mut files = health_cases();
        let mut overlay = files.split_off(4);
        base.write_batch(&StoreBatch { files: &files, ..Default::default() }).unwrap();
        let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
        overlay.push(file("b.ts", "fixed"));
        overlay.push(shared::FileRecord { node_count: 0, ..file("m.ts", "added") });
        layer.overlay.write_batch(&StoreBatch { files: &overlay, ..Default::default() }).unwrap();
        let store = layer.into_store();
        let health = store.index_health().unwrap();
        assert_eq!(health.needs_reindex, ["a.ts", "m.ts", "z.ts"]);
        assert_eq!(health.parse_errors, ["c.ts", "y.ts"]);
        let mut expected = IndexHealth::default();
        for file in store.all_files().unwrap() {
            match shared::missing_symbols(&file) {
                Some(MissingSymbols::NeedsReindex) => expected.needs_reindex.push(file.path),
                Some(MissingSymbols::ParseErrors) => expected.parse_errors.push(file.path),
                None => {}
            }
        }
        expected.needs_reindex.sort();
        expected.parse_errors.sort();
        assert_eq!(health, expected);
    }
}
