// codechi:test zit
//! `Store::last_indexed_at`: the numeric maximum timestamp through writer and reader handles.

mod integration {
    use crate::database::test_store::file;
    use crate::database::test_store::writer;
    use crate::Store;
    use crate::StoreBatch;

    fn write_files(store: &Store, timestamps: &[(&str, i64)]) {
        let files: Vec<_> = timestamps
            .iter()
            .map(|(path, timestamp)| {
                let mut record = file(path, "hash");
                record.indexed_at = *timestamp;
                record
            })
            .collect();
        store
            .write_batch(&StoreBatch {
                files: &files,
                ..StoreBatch::default()
            })
            .expect("write files");
    }

    #[test]
    fn zit_an_empty_store_has_no_last_indexed_timestamp() {
        let (_dir, store) = writer("last-indexed-empty");
        let reader = Store::open_reader(store.path()).expect("open reader");

        assert_eq!(store.last_indexed_at().expect("writer read"), None);
        assert_eq!(reader.last_indexed_at().expect("reader read"), None);
    }

    #[test]
    fn zit_the_numeric_maximum_is_not_path_or_insertion_order() {
        let (_dir, store) = writer("last-indexed-order");
        write_files(&store, &[("z.ts", 9), ("m.ts", 100), ("a.ts", 20)]);
        let reader = Store::open_reader(store.path()).expect("open reader");

        assert_eq!(store.last_indexed_at().expect("writer read"), Some(100));
        assert_eq!(reader.last_indexed_at().expect("reader read"), Some(100));
    }

    #[test]
    fn zit_signed_timestamps_and_zero_are_values_not_empty_sentinels() {
        let (_dir, store) = writer("last-indexed-signed");
        write_files(&store, &[("min.ts", i64::MIN)]);
        assert_eq!(store.last_indexed_at().expect("minimum"), Some(i64::MIN));

        write_files(&store, &[("negative.ts", -2), ("lower.ts", -10)]);
        assert_eq!(store.last_indexed_at().expect("negative maximum"), Some(-2));

        write_files(&store, &[("zero.ts", 0)]);
        assert_eq!(store.last_indexed_at().expect("zero maximum"), Some(0));

        write_files(&store, &[("max.ts", i64::MAX)]);
        assert_eq!(store.last_indexed_at().expect("maximum"), Some(i64::MAX));
    }

    #[test]
    fn zit_a_reader_sees_the_current_maximum_after_writes_and_deletions() {
        let (_dir, store) = writer("last-indexed-current");
        let reader = Store::open_reader(store.path()).expect("open reader");
        write_files(&store, &[("a.ts", 100), ("z.ts", 20)]);
        assert_eq!(reader.last_indexed_at().expect("initial maximum"), Some(100));

        write_files(&store, &[("a.ts", 5)]);
        assert_eq!(reader.last_indexed_at().expect("updated maximum"), Some(20));

        store.delete_file_rows("z.ts").expect("delete maximum");
        assert_eq!(reader.last_indexed_at().expect("remaining maximum"), Some(5));

        store.delete_file_rows("a.ts").expect("delete last file");
        assert_eq!(reader.last_indexed_at().expect("empty again"), None);
    }
}
