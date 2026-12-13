use ::shared::test_support::TempDir;
use server_host_maintenance::maintenance::{append_window_record, WindowRecord, MAINTENANCE_RECORD_FILE};

#[test]
fn retains_only_the_latest_thirty_complete_records() {
    let dir = TempDir::new("maintenance-cap");
    for i in 0..35 {
        append_window_record(
            &dir.path,
            &WindowRecord { started_at: i, finished_at: i + 1, steps: vec![], error: None },
        )
        .unwrap();
    }
    let data = std::fs::read_to_string(dir.join(MAINTENANCE_RECORD_FILE)).unwrap();
    let records: Vec<WindowRecord> = data.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    assert_eq!(records.len(), 30);
    assert_eq!(records.first().unwrap().started_at, 5);
    assert_eq!(records.last().unwrap().finished_at, 35);
    let names: Vec<_> = std::fs::read_dir(&dir.path).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(names, [std::ffi::OsString::from(MAINTENANCE_RECORD_FILE)]);
}
