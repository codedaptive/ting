// codechi:test zit
mod integration {
    use super::super::overlay_fixture_tests::fixture;
    use crate::FileReads;

    #[test]
    fn zit_status_reads_layered_file_paths() {
        let f = fixture("layered-file-paths");
        let store = f.layer.into_store();
        let paths = FileReads::file_paths(&store).unwrap();
        assert_eq!(paths, ["a.ts", "b.ts"]);
        assert_eq!(paths, store.all_files().unwrap().into_iter().map(|f| f.path).collect::<Vec<_>>());
    }
}
