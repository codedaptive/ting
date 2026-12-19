// codechi:test zit
mod integration {
    use crate::database::test_store::seeded;
    use crate::FileReads;

    #[test]
    fn zit_status_reads_file_paths() {
        let (_dir, store) = seeded("file-paths");
        let paths = FileReads::file_paths(&store).unwrap();
        assert_eq!(paths, ["a.ts", "b.ts"]);
        assert_eq!(paths, store.all_files().unwrap().into_iter().map(|f| f.path).collect::<Vec<_>>());
    }
}
