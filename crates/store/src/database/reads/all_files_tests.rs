// codechi:test zit
//! `Store::all_files`: by path.

mod integration {
    use crate::database::test_store::seeded;

    #[test]
    fn zit_lists_every_file_by_path() {
        let (_dir, store) = seeded("all-files");
        let paths: Vec<String> = store
            .all_files()
            .expect("read")
            .into_iter()
            .map(|f| f.path)
            .collect();
        assert_eq!(paths, ["a.ts", "b.ts"]);
    }
}
