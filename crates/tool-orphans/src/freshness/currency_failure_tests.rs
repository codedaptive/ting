// codechi:test rit
use crate::freshness::currency_failure;
use shared::PROGRAM_NAME;

#[test]
fn no_unsynced_files_has_no_failure() {
    assert_eq!(currency_failure(&[]), None);
}

#[test]
fn one_unsynced_file_uses_singular() {
    assert_eq!(currency_failure(&["a.rs".into()]), Some(format!("✗ the index has not caught up with 1 file: a.rs. Let it sync (or run `{PROGRAM_NAME} sync`) and run again.")));
}

#[test]
fn five_unsynced_files_are_all_listed() {
    let paths = ["a", "b", "c", "d", "e"].map(String::from);
    assert_eq!(currency_failure(&paths), Some(format!("✗ the index has not caught up with 5 files: a, b, c, d, e. Let it sync (or run `{PROGRAM_NAME} sync`) and run again.")));
}

#[test]
fn seven_unsynced_files_report_two_more() {
    let paths = ["a", "b", "c", "d", "e", "f", "g"].map(String::from);
    assert_eq!(currency_failure(&paths), Some(format!("✗ the index has not caught up with 7 files: a, b, c, d, e, and 2 more. Let it sync (or run `{PROGRAM_NAME} sync`) and run again.")));
}
