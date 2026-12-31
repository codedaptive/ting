// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;
    use crate::database::test_store::file;
    use crate::StoreBatch;

    #[test]
    fn zit_status_reads_layered_files_by_paths() {
        let f = fixture("layered-files-by-paths");
        f.layer.overlay.write_batch(&StoreBatch {
            files: &[file("c.ts", "added"), file("skip.ts", "skip")],
            ..Default::default()
        }).unwrap();
        let store = f.layer.into_store();
        let paths = ["d.ts", "c.ts", "missing", "b.ts", "a.ts", "c.ts"];
        let files = store.files_by_paths(&paths).unwrap();
        assert_eq!(files, [file("a.ts", "new"), file("b.ts", "base"), file("c.ts", "added")]);
        let visible: Vec<_> = store.all_files().unwrap().into_iter()
            .filter(|file| paths.contains(&file.path.as_str())).collect();
        assert_eq!(files, visible);
    }
}
