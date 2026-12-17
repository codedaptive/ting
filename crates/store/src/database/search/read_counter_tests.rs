// codechi:test zit
//! `read_counter`: reads the counter under the key it is given, absent as `None`, unreadable text as an error.

mod integration {
    use crate::database::search::read_counter::read_counter;
    use crate::database::test_store::writer;
    use crate::database::StoreError;
    use crate::row::RowError;

    #[test]
    fn zit_reads_the_counter_under_its_own_key_only() {
        let (_dir, store) = writer("read-counter");
        assert_eq!(read_counter(store.rows().as_ref(), "one").expect("read"), None);
        store.set_metadata("one", "5", 1).expect("set");
        store.set_metadata("two", "9", 1).expect("set");
        assert_eq!(read_counter(store.rows().as_ref(), "one").expect("read"), Some(5));
        assert_eq!(read_counter(store.rows().as_ref(), "two").expect("read"), Some(9));
        assert_eq!(read_counter(store.rows().as_ref(), "three").expect("read"), None);
    }

    #[test]
    fn zit_text_that_is_not_a_count_is_an_error() {
        let (_dir, store) = writer("read-counter-bad");
        store.set_metadata("one", "1.5", 1).expect("set");
        assert!(matches!(
            read_counter(store.rows().as_ref(), "one"),
            Err(StoreError::Row(RowError::UnknownValue { column: "value", ref value })) if value == "1.5"
        ));
    }
}
