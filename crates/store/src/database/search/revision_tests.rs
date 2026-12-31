// codechi:test zit
//! `Store::revision`: 0 before any commit, one step per committed write transaction, none for `set_metadata`, and
//! read by a second connection.

mod integration {
    use crate::database::test_store::seeded;
    use crate::database::test_store::writer;
    use crate::database::Store;
    use crate::database::StoreBatch;
    use crate::HideCauses;

    #[test]
    fn zit_a_store_nothing_committed_to_reads_0() {
        let (_dir, store) = writer("revision-fresh");
        assert_eq!(store.revision().expect("read"), 0);
    }

    #[test]
    fn zit_every_committed_write_transaction_moves_it_one_step() {
        let (_dir, store) = seeded("revision-steps");
        let mut last = store.revision().expect("read");
        assert!(last > 0, "the seeding batch committed");
        let mut step = |what: &str| {
            let now = store.revision().expect("read");
            assert_eq!(now, last + 1, "{what}");
            last = now;
        };
        store
            .write_batch(&StoreBatch::default())
            .expect("an empty batch");
        step("an empty write_batch");
        store.park_references(&[], &HideCauses::new()).expect("park nothing");
        step("park_references");
        store.delete_references_by_row_id(&[1], &HideCauses::new()).expect("delete");
        step("delete_references_by_row_id");
        store.delete_file_rows("a.ts").expect("delete");
        step("delete_file_rows");
        store.delete_file_rows("absent.ts").expect("delete nothing");
        step("delete_file_rows of a path with no rows");
    }

    #[test]
    fn zit_set_metadata_does_not_move_it() {
        let (_dir, store) = seeded("revision-metadata");
        let before = store.revision().expect("read");
        store.set_metadata("k", "v", 1).expect("set");
        assert_eq!(store.revision().expect("read"), before);
    }

    #[test]
    fn zit_a_reader_sees_each_commit() {
        let (dir, store) = seeded("revision-reader");
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).expect("a reader");
        let first = reader.revision().expect("read");
        assert_eq!(first, store.revision().expect("read"));
        store.write_batch(&StoreBatch::default()).expect("write");
        assert_eq!(reader.revision().expect("read"), first + 1);
    }
}
