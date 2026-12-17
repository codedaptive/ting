// codechi:test rit
//! Tests of `discard_replaced_index`, in the integration group: a real index file and this process's own lock records
//! in a temp root.

use super::discard_replaced_index;
use host_lock::writer::{
    release_writer_lock, try_acquire_writer_lock, writer_pid_path, WriterAcquire, REBUILD_LOCK_FILE, WRITER_LOCK_FILE,
};
use repo_state::git::temp_dir;
use std::fs;
use std::io::ErrorKind;
use store::location::database_path;

mod integration {
    use super::*;

    #[test]
    fn discard_replaced_index_refuses_this_process_own_locks() {
        struct Row {
            name: &'static str,
            own: Option<&'static str>,
            error: Option<ErrorKind>,
        }
        let rows = [
            Row { name: "own writer.pid", own: Some(WRITER_LOCK_FILE), error: Some(ErrorKind::WouldBlock) },
            Row { name: "own rebuild.pid", own: Some(REBUILD_LOCK_FILE), error: Some(ErrorKind::WouldBlock) },
            Row { name: "no locks", own: None, error: None },
        ];
        for row in rows {
            let root = temp_dir("discard-replaced-index");
            let db = database_path(&root);
            fs::create_dir_all(db.parent().unwrap()).unwrap();
            fs::write(&db, "index").unwrap();
            let held = row.own.map(|file| {
                let taken = try_acquire_writer_lock(&root, "test", file).unwrap();
                assert!(matches!(taken, WriterAcquire::Acquired { .. }), "{}: own lock taken", row.name);
                (file, fs::read(writer_pid_path(&root, file)).unwrap())
            });
            let result = discard_replaced_index(&root, None);
            assert_eq!(result.err().map(|e| e.kind()), row.error, "{}: result", row.name);
            assert_eq!(db.exists(), row.error.is_some(), "{}: index left", row.name);
            for file in [WRITER_LOCK_FILE, REBUILD_LOCK_FILE] {
                let before = held.as_ref().filter(|(own, _)| *own == file).map(|(_, bytes)| bytes.clone());
                assert_eq!(fs::read(writer_pid_path(&root, file)).ok(), before, "{}: {file}", row.name);
            }
            if let Some((file, _)) = held {
                release_writer_lock(&root, file);
            }
        }
    }
}
