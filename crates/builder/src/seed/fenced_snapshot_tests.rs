// codechi:test rit
//! Tests of `fenced_snapshot`: unit cases at the top level; cases that need a second live process or connection in `mod integration`.

mod integration {
    use std::path::Path;

    use host_lock::writer::{writer_pid_path, WRITER_LOCK_FILE};
    use repo_state::git::temp_dir;
    use store::location::database_path;
    use store::Store;

    use super::super::fenced_snapshot::fenced_snapshot;
    use super::super::live_holder::LiveHolder;
    use super::super::side_file::side_file;
    use super::super::SeedError;

    /// A source worktree with an index database, closed.
    fn indexed_source(root: &Path) -> std::path::PathBuf {
        let db = database_path(root);
        drop(Store::open_writer(&db).unwrap());
        db
    }

    #[test]
    fn rit_a_live_other_holder_of_the_source_writer_lock_makes_the_source_busy_and_keeps_its_lock() {
        let dir = temp_dir("fenced-live-holder");
        let source = dir.join("source");
        let db = indexed_source(&source);
        let staged = dir.join("staged.db");
        let holder = LiveHolder::start();
        let record = holder.holds_writer_lock(&source);
        let answer = fenced_snapshot(&source, None, &db, &staged, None, &|| Ok(()));
        assert_eq!(
            answer,
            Err(SeedError::SourceBusy(format!("{}'s writer lock is held by another process", source.display())))
        );
        assert!(!staged.exists(), "no copy is made while another process holds the source");
        assert_eq!(std::fs::read(writer_pid_path(&source, WRITER_LOCK_FILE)).unwrap(), record);
    }

    #[test]
    fn rit_a_read_transaction_on_a_second_connection_keeps_the_wal_and_makes_the_source_busy() {
        let dir = temp_dir("fenced-wal-reader");
        let source = dir.join("source");
        let db = indexed_source(&source);
        let staged = dir.join("staged.db");
        let writer = rusqlite::Connection::open(&db).unwrap();
        writer
            .execute_batch("PRAGMA wal_autocheckpoint=0; CREATE TABLE seed_probe(x); INSERT INTO seed_probe VALUES (1);")
            .unwrap();
        let reader = rusqlite::Connection::open(&db).unwrap();
        reader.execute_batch("BEGIN").unwrap();
        let rows: i64 = reader.query_row("SELECT count(*) FROM seed_probe", [], |row| row.get(0)).unwrap();
        assert_eq!(rows, 1);
        let wal = std::fs::metadata(side_file(&db, "-wal")).unwrap().len();
        assert!(wal > 0, "the WAL holds committed frames before the snapshot");
        match fenced_snapshot(&source, None, &db, &staged, None, &|| Ok(())) {
            Err(SeedError::SourceBusy(reason)) => {
                assert!(reason.starts_with("the source WAL held "), "{reason}");
                assert!(!reason.starts_with("the source WAL held 0 bytes before"), "{reason}");
            }
            other => panic!("expected SourceBusy for a held WAL, got {other:?}"),
        }
        assert!(!writer_pid_path(&source, WRITER_LOCK_FILE).exists(), "the seed released the source's writer lock");
        drop(reader);
        drop(writer);
    }
}
