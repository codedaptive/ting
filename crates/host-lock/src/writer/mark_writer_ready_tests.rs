// codechi:test zit
mod integration {
    use super::super::test_project::project;
    use super::super::{mark_writer_ready, read_writer_lock, try_acquire_writer_lock, writer_pid_path};
    use ::store::location::WRITER_LOCK_FILE;
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn zit_the_holder_marks_its_record_ready_keeping_its_stamp() {
        let (_tmp, root) = project("ready", "p");
        try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
        let before = read_writer_lock(&root, WRITER_LOCK_FILE).unwrap();
        mark_writer_ready(&root).unwrap();
        let after = read_writer_lock(&root, WRITER_LOCK_FILE).unwrap();
        assert_eq!(after.ready, Some(true));
        assert_eq!(after.root, before.root);
        assert_eq!(after.pid_start, before.pid_start);
    }

    #[test]
    fn zit_marking_an_already_ready_writer_writes_nothing() {
        let (_tmp, root) = project("ready-again", "p");
        try_acquire_writer_lock(&root, "builder", WRITER_LOCK_FILE).unwrap();
        mark_writer_ready(&root).unwrap();
        let pid_path = writer_pid_path(&root, WRITER_LOCK_FILE);
        // A fixed past instant: any rewrite installs a file stamped with the current time,
        // so the mtime check catches it even where two fast writes share a timestamp.
        let past = UNIX_EPOCH + Duration::from_secs(1_000_000_000);
        std::fs::OpenOptions::new()
            .write(true)
            .open(&pid_path)
            .unwrap()
            .set_modified(past)
            .unwrap();
        let bytes_before = std::fs::read(&pid_path).unwrap();
        #[cfg(unix)]
        let meta_before = std::fs::metadata(&pid_path).unwrap();
        mark_writer_ready(&root).unwrap();
        let meta_after = std::fs::metadata(&pid_path).unwrap();
        assert_eq!(std::fs::read(&pid_path).unwrap(), bytes_before);
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            assert_eq!(meta_after.ino(), meta_before.ino(), "writer.pid replaced");
        }
        assert_eq!(meta_after.modified().unwrap(), past);
    }
}
