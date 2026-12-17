// codechi:test zit
//! `Store::file_by_path`: the record, or `None`.

mod integration {
    use crate::database::test_store::file;
    use crate::database::test_store::seeded;

    #[test]
    fn zit_reads_back_the_record() {
        let (_dir, store) = seeded("file-by-path");
        assert_eq!(
            store.file_by_path("a.ts").expect("read"),
            Some(file("a.ts", "ha"))
        );
        assert_eq!(store.file_by_path("c.ts").expect("read"), None);
    }
}
