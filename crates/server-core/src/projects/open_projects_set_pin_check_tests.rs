// codechi:test rit
use super::test_opener::{counting_opener, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[test]
fn zut_project_pin_check_is_set_once_and_the_first_check_remains() {
    let tmp = TempDir::new("pin-once");
    let root = std::fs::canonicalize(&tmp.path).unwrap();
    let table = OpenProjects::new(
        counting_opener(Arc::new(Counts::default())),
        Some(Duration::from_secs(60)),
    );
    assert!(table.set_pin_check(Arc::new(|_| true)));
    assert!(!table.set_pin_check(Arc::new(|_| false)));
    drop(table.open(&tmp.path).unwrap());
    assert!(table.close_idle(Instant::now() + Duration::from_secs(60)).is_empty());
    assert_eq!(table.roots(), vec![root]);
}
