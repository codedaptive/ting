// codechi:test zit
//! `truncate_wal`: the Kit's maintenance pass stopped at the VACUUM boundary. Reaching it is `Checkpointed` (the
//! TRUNCATE ran, busy or not); a refusal before the checkpoint, such as an open transaction, is `Refused`.

use persistence_kit::{IsolationLevel, Storage, StorageError};

use super::test_wal::{
    freelist_and_pages, grow_wal_then_kill, holder, holder_with_freelist, pinning_reader, wal_len,
    wal_path, MIB,
};
use super::truncate_outcome::TruncateOutcome;
use super::truncate_wal::truncate_wal;
use crate::database::base::kit_storage::kit_storage;
use crate::test_dir::TestDir;

// Every test here runs on a real SQLite file; two also use a child process or wait out a real busy timeout.
mod integration {
    use super::*;

    #[test]
    fn zit_never_vacuums() {
        let dir = TestDir::new("truncate-wal-no-vacuum");
        let path = dir.join("index.db");
        let holder = holder_with_freelist(&path, MIB / 2);
        let before = freelist_and_pages(&holder);
        assert!(before.0 > 0, "the fixture left no freelist pages");
        let storage = kit_storage(&path, 2.0).unwrap();
        assert_eq!(truncate_wal(&storage), TruncateOutcome::Checkpointed);
        assert_eq!(wal_len(&path), 0);
        assert_eq!(freelist_and_pages(&holder), before);
    }

    #[test]
    fn zit_an_open_transaction_is_refused() {
        let dir = TestDir::new("truncate-wal-not-quiescent");
        let path = dir.join("index.db");
        let _holder = holder(&path, MIB / 4);
        let storage = kit_storage(&path, 2.0).unwrap();
        let mut ran = false;
        // The checks run inside the open transaction; the block's error rolls it back.
        let _ = storage.transaction(IsolationLevel::Serializable, &mut |_| {
            let before = wal_len(&path);
            assert_eq!(truncate_wal(&storage), TruncateOutcome::Refused);
            assert_eq!(wal_len(&path), before);
            ran = true;
            Err(StorageError::BackendError {
                underlying: "roll back".into(),
            })
        });
        assert!(ran, "the transaction block ran");
    }

    #[test]
    fn truncates_a_wal_no_other_connection_holds() {
        let dir = TestDir::new("truncate-wal-alone");
        let path = dir.join("index.db");
        grow_wal_then_kill(&path, MIB / 2);
        let storage = kit_storage(&path, 2.0).unwrap();
        assert!(wal_len(&path) >= MIB / 2);
        assert_eq!(truncate_wal(&storage), TruncateOutcome::Checkpointed);
        // Checked while the Kit connection is open: its close, the last one, would delete the WAL anyway.
        assert!(wal_path(&path).exists());
        assert_eq!(wal_len(&path), 0);
    }

    #[test]
    fn a_pinned_reader_is_checkpointed_without_shrinking_the_wal() {
        // The TRUNCATE waits out the Kit connection's 2 s busy timeout on the pinned reader
        let dir = TestDir::new("truncate-wal-pinned");
        let path = dir.join("index.db");
        let _holder = holder(&path, MIB / 2);
        let _reader = pinning_reader(&path);
        let before = wal_len(&path);
        let storage = kit_storage(&path, 2.0).unwrap();
        // A busy TRUNCATE still reaches the Vacuum boundary, where the cancel stops it (`zit_never_vacuums` covers VACUUM).
        assert_eq!(truncate_wal(&storage), TruncateOutcome::Checkpointed);
        assert_eq!(wal_len(&path), before);
    }
}
