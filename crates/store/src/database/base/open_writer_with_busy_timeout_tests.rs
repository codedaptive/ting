// codechi:test zit
//! `Store::open_writer_with_busy_timeout`: a second writer fails fast, with `is_busy`, while the first holds the lock.

mod integration {
    use std::time::{Duration, Instant};

    use crate::database::test_store::writer;
    use crate::database::Store;
    use crate::database::StoreBatch;

    const SHORT: Duration = Duration::from_millis(100);

    #[test]
    fn zit_a_write_behind_another_writers_transaction_is_busy_and_fails_fast() {
        let (dir, first) = writer("busy-write");
        let second = Store::open_writer_with_busy_timeout(&dir.join(".ccting/ccting.db"), SHORT)
            .expect("open the second writer");
        first
            .write_transaction(|_| {
                let started = Instant::now();
                let err = second
                    .write_batch(&StoreBatch::default())
                    .expect_err("the first writer holds the lock");
                assert!(err.is_busy(), "{err:?}");
                assert!(
                    started.elapsed() < Duration::from_secs(5),
                    "{:?}",
                    started.elapsed()
                );
                Ok(())
            })
            .expect("the first writer commits");
        second
            .write_batch(&StoreBatch::default())
            .expect("the lock is free again");
    }

    #[test]
    fn zit_opening_behind_another_writers_transaction_is_busy() {
        let (dir, first) = writer("busy-open");
        first
            .write_transaction(|_| {
                let err =
                    Store::open_writer_with_busy_timeout(&dir.join(".ccting/ccting.db"), SHORT)
                        .err()
                        .expect("the Kit's open needs the lock");
                assert!(err.is_busy(), "{err:?}");
                Ok(())
            })
            .expect("the first writer commits");
    }

    #[test]
    fn zit_the_timeout_is_kept_for_a_reconnect() {
        let (dir, store) = writer("busy-keep");
        drop(store);
        let store = Store::open_writer_with_busy_timeout(&dir.join(".ccting/ccting.db"), SHORT)
            .expect("open");
        assert_eq!(store.busy_timeout_secs, 0.1);
        let default = Store::open_writer(&dir.join(".ccting/ccting.db")).expect("open");
        assert_eq!(default.busy_timeout_secs, 30.0);
    }
}
