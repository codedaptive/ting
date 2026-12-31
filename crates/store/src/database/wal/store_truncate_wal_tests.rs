// codechi:test zit
//! `Store::truncate_wal` checkpoints writers and refuses readers and open transactions.

mod integration {
    use super::super::test_wal::wal_len;
    use super::super::truncate_outcome::TruncateOutcome;
    use crate::database::test_store::seeded;
    use crate::database::Store;

    #[test]
    fn zit_writer_truncate_empties_the_wal() {
        let (dir, store) = seeded("store-truncate-writer");
        let path = dir.join(".ccting/ccting.db");
        assert!(wal_len(&path) > 0);

        assert_eq!(store.truncate_wal(), TruncateOutcome::Checkpointed);
        assert_eq!(wal_len(&path), 0);
    }

    #[test]
    fn zit_open_write_transaction_is_refused() {
        let (dir, store) = seeded("store-truncate-transaction");
        let path = dir.join(".ccting/ccting.db");
        let (before, outcome, after) = store
            .write_transaction(|_rows| {
                let before = wal_len(&path);
                let outcome = store.truncate_wal();
                let after = wal_len(&path);
                Ok((before, outcome, after))
            })
            .unwrap();

        assert!(before > 0);
        assert_eq!(outcome, TruncateOutcome::Refused);
        assert_eq!(after, before);
    }

    #[test]
    fn zit_reader_is_refused_and_leaves_the_wal() {
        let (dir, _writer) = seeded("store-truncate-reader");
        let path = dir.join(".ccting/ccting.db");
        assert!(wal_len(&path) > 0);
        let reader = Store::open_reader(&path).unwrap();
        let before = wal_len(&path);
        assert!(before > 0);

        assert_eq!(reader.truncate_wal(), TruncateOutcome::Refused);
        assert_eq!(wal_len(&path), before);
    }
}
