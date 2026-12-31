// codechi:test rit
use super::{last_window_record, MAINTENANCE_RECORD_FILE};
use ::shared::test_support::TempDir;

#[test]
fn missing_file_has_no_record() {
    let dir = TempDir::new("maintenance-missing");
    assert!(last_window_record(&dir.path).is_none());
}

#[test]
fn garbage_tail_is_skipped_back_to_last_parseable_line() {
    let dir = TempDir::new("maintenance-garbage");
    std::fs::write(dir.join(MAINTENANCE_RECORD_FILE), concat!(
        "{\"startedAt\":1,\"finishedAt\":2,\"steps\":[]}\n",
        "garbage\n",
        "{\"startedAt\":3,\"finishedAt\":4,\"steps\":[]}\n",
        "{broken\n"
    )).unwrap();
    let record = last_window_record(&dir.path).unwrap();
    assert_eq!((record.started_at, record.finished_at), (3, 4));
}

#[test]
fn unreadable_file_has_no_record() {
    let dir = TempDir::new("maintenance-unreadable");
    std::fs::create_dir(dir.join(MAINTENANCE_RECORD_FILE)).unwrap();
    assert!(last_window_record(&dir.path).is_none());
}
