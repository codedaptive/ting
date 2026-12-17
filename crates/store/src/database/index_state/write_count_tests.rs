// codechi:test zit
//! `Store::write_count`: 0 without a count, else the stored count.

mod integration {
    use crate::database::test_store::writer;
    use crate::Store;

    #[test]
    fn zit_write_count() {
        // (case, stored count, expected)
        for (case, stored, expected) in [("no-count", None, 0), ("counted", Some("7"), 7)] {
            let (_dir, store) = writer(case);
            if let Some(stored) = stored {
                store.set_metadata("write_count", stored, 1).unwrap();
            }
            assert_eq!(store.write_count().unwrap(), expected, "{case}");
            let reader = Store::open_reader(store.path()).unwrap();
            assert_eq!(reader.write_count().unwrap(), expected, "{case}: reader");
        }
    }
}
