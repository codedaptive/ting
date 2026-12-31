// codechi:test zut
use super::test_opener::{counting_opener, counting_status_opener, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[test]
fn the_least_recently_used_project_is_due_first() {
    let tmp = TempDir::new("proj-due");
    let idle = Duration::from_secs(60);
    let table = OpenProjects::new(counting_opener(Arc::new(Counts::default())), Some(idle));
    assert_eq!(table.next_due(&table.table.lock().unwrap()), None);
    let before = Instant::now();
    drop(table.open(&tmp.path).unwrap());
    let due = table.next_due(&table.table.lock().unwrap()).unwrap();
    assert!(due >= before + idle && due <= Instant::now() + idle);
    let never = OpenProjects::new(counting_opener(Arc::new(Counts::default())), None);
    drop(never.open(&tmp.path).unwrap());
    assert_eq!(never.next_due(&never.table.lock().unwrap()), None);
}

#[test]
fn zut_project_pin_next_due_skips_the_recorded_pinned_oldest_row() {
    let tmp = TempDir::new("pin-due-peer");
    let (pinned, peer) = (tmp.join("pinned"), tmp.join("peer"));
    std::fs::create_dir_all(&pinned).unwrap();
    std::fs::create_dir_all(&peer).unwrap();
    let pinned_root = std::fs::canonicalize(&pinned).unwrap();
    let table = OpenProjects::new(
        counting_opener(Arc::new(Counts::default())),
        Some(Duration::from_secs(60)),
    );
    let expected = pinned_root.clone();
    assert!(table.set_pin_check(Arc::new(move |root| root == expected)));
    drop(table.open(&pinned).unwrap());
    drop(table.open(&peer).unwrap());
    let used = Instant::now();
    {
        let mut rows = table.table.lock().unwrap();
        rows.rows[0].used_at = used;
        rows.rows[1].used_at = used + Duration::from_secs(10);
    }
    assert!(table.close_idle(used + Duration::from_secs(60)).is_empty());
    assert_eq!(table.next_due(&table.table.lock().unwrap()), Some(used + Duration::from_secs(70)));
}

#[test]
fn zut_project_pin_next_due_is_none_when_all_rows_are_recorded_pinned() {
    let tmp = TempDir::new("pin-due-all");
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let table = OpenProjects::new(
        counting_opener(Arc::new(Counts::default())),
        Some(Duration::from_secs(60)),
    );
    let checks = Arc::new(AtomicUsize::new(0));
    let count = checks.clone();
    assert!(table.set_pin_check(Arc::new(move |_| {
        count.fetch_add(1, Ordering::SeqCst);
        true
    })));
    drop(table.open(&a).unwrap());
    drop(table.open(&b).unwrap());
    assert!(table.close_idle(Instant::now() + Duration::from_secs(60)).is_empty());
    assert_eq!(checks.load(Ordering::SeqCst), 2);
    assert_eq!(table.next_due(&table.table.lock().unwrap()), None);
    assert_eq!(checks.load(Ordering::SeqCst), 2);
}

#[test]
fn zut_project_pin_next_due_without_a_check_still_uses_the_oldest_row() {
    let tmp = TempDir::new("pin-due-default");
    let table = OpenProjects::new(
        counting_opener(Arc::new(Counts::default())),
        Some(Duration::from_secs(60)),
    );
    drop(table.open(&tmp.path).unwrap());
    let used = Instant::now();
    table.table.lock().unwrap().rows[0].used_at = used;
    assert_eq!(table.next_due(&table.table.lock().unwrap()), Some(used + Duration::from_secs(60)));
}

#[test]
fn the_oldest_status_open_can_be_due_before_a_tool_row() {
    let idle = Duration::from_secs(60);
    let projects = OpenProjects::new(counting_opener(Arc::default()), Some(idle))
        .with_status_opener(counting_status_opener(Arc::default()));
    let root = std::path::Path::new("/status");
    drop(projects.open_status_in(root, None, None).unwrap());
    drop(projects.open_in(root, None).unwrap());
    let mut table = projects.table.lock().unwrap();
    let used = Instant::now();
    table.status[0].used_at = used;
    table.rows[0].used_at = used + idle;
    assert_eq!(projects.next_due(&table), Some(used + idle));
}

#[test]
fn a_pinned_status_open_is_not_due() {
    let idle = Duration::from_secs(60);
    let projects = OpenProjects::new(counting_opener(Arc::default()), Some(idle))
        .with_status_opener(counting_status_opener(Arc::default()));
    let root = std::path::Path::new("/status");
    drop(projects.open_status_in(root, None, None).unwrap());
    drop(projects.open_in(root, None).unwrap());
    let mut table = projects.table.lock().unwrap();
    let used = Instant::now();
    table.status[0].used_at = used;
    table.status[0].pinned = true;
    table.rows[0].used_at = used + idle;
    assert_eq!(projects.next_due(&table), Some(used + idle + idle));
}
