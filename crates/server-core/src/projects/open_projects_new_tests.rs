// codechi:test zit
use super::test_opener::{counting_opener, Counts};
use super::OpenProjects;
use std::sync::Arc;
use std::time::Duration;

#[test]
fn a_new_table_is_empty_with_its_idle_timeout() {
    let table = OpenProjects::new(
        counting_opener(Arc::new(Counts::default())),
        Some(Duration::from_secs(3)),
    );
    assert!(table.roots().is_empty());
    assert_eq!(table.idle_timeout(), Some(Duration::from_secs(3)));
}
