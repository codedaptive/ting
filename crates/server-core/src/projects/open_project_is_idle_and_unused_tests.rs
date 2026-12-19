// codechi:test zit
use super::{FakeProject, OpenProject};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[test]
fn zut_project_pin_a_row_is_idle_once_unused_for_the_timeout_and_held_by_the_table_alone() {
    let used = Instant::now();
    let idle = Duration::from_secs(60);
    let row = OpenProject {
        root: "/r".into(),
        folder: None,
        stamp: None,
        handle: Arc::new(FakeProject { root: "/r".into() }),
        used_at: used,
        pinned: false,
        hook_pending: false,
    };
    assert!(!row.is_idle_and_unused(used + Duration::from_secs(59), idle));
    assert!(row.is_idle_and_unused(used + Duration::from_secs(60), idle));
    let in_use = row.handle.clone();
    assert!(!row.is_idle_and_unused(used + Duration::from_secs(60), idle));
    drop(in_use);
    assert!(row.is_idle_and_unused(used + Duration::from_secs(60), idle));
}
