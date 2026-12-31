// codechi:test zit
mod integration {
    use std::time::Duration;

    use crate::database::test_store::writer;
    use crate::database::wal::test_wal::{holder, pinning_reader};
    use crate::test_dir::TestDir;
    use crate::{Store, StoreError};

    fn write_many_commits(store: &Store) -> Result<(), StoreError> {
        let a = "a".repeat(131_072);
        let b = "b".repeat(131_072);
        for i in 0..100 {
            store.set_metadata("fold-payload", if i % 2 == 0 { &a } else { &b }, i)?;
        }
        Ok(())
    }

    #[test]
    fn zit_idle_readers_do_not_pin_the_wal() {
        let (dir, writer) = writer("fold-idle-readers");
        let path = dir.join(".ccting/ccting.db");
        let first = Store::open_reader(&path).unwrap();
        let second = Store::open_reader(&path).unwrap();
        assert_eq!(first.metadata("fold-payload").unwrap(), None);
        assert_eq!(second.metadata("fold-payload").unwrap(), None);

        write_many_commits(&writer).unwrap();
        writer.set_metadata("last", "visible", 100).unwrap();
        assert!(writer.wal_size_bytes() > 0);
        writer.fold_wal().unwrap();
        assert_eq!(writer.wal_size_bytes(), 0);
        assert_eq!(first.metadata("last").unwrap().as_deref(), Some("visible"));
        assert_eq!(second.metadata("last").unwrap().as_deref(), Some("visible"));
    }

    #[test]
    fn zit_a_held_read_transaction_stops_the_fold() {
        let dir = TestDir::new("fold-pinned-reader");
        let path = dir.join("index.db");
        let writer = Store::open_writer_with_busy_timeout(&path, Duration::from_millis(100)).unwrap();
        let _holder = holder(&path, 0);
        let reader = pinning_reader(&path);
        write_many_commits(&writer).unwrap();
        assert!(writer.wal_size_bytes() > 0);
        writer.fold_wal().unwrap();
        assert!(writer.wal_size_bytes() > 0);
        drop(reader);
        writer.fold_wal().unwrap();
        assert_eq!(writer.wal_size_bytes(), 0);
    }

    #[test]
    fn zit_fold_inside_a_cold_build_leaves_the_wal_to_the_bracket() {
        let (_dir, writer) = writer("fold-nested-cold-build");
        writer
            .with_cold_build(|store| {
                write_many_commits(store)?;
                assert!(store.wal_size_bytes() > 0);
                store.fold_wal()?;
                assert!(store.wal_size_bytes() > 0);
                Ok(())
            })
            .unwrap();
        assert_eq!(writer.wal_size_bytes(), 0);
    }

    #[test]
    fn zit_a_reader_cannot_fold() {
        let (dir, _writer) = writer("fold-reader-refused");
        let reader = Store::open_reader(&dir.join(".ccting/ccting.db")).unwrap();
        assert!(matches!(reader.fold_wal(), Err(StoreError::ReadOnly)));
    }
}
