// codechi:test rit
use super::test_opener::{counting_opener, counting_status_opener, counting_opener_in, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[test]
fn closes_the_projects_idle_past_the_timeout_and_keeps_the_rest() {
    let tmp = TempDir::new("proj-idle");
    let (a, b) = (tmp.join("a"), tmp.join("b"));
    std::fs::create_dir_all(&a).unwrap();
    std::fs::create_dir_all(&b).unwrap();
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(
        counting_opener(counts.clone()),
        Some(Duration::from_secs(600)),
    );
    drop(table.open(&a).unwrap());
    let a_used = Instant::now();
    assert!(table
        .close_idle(a_used + Duration::from_secs(300))
        .is_empty());
    std::thread::sleep(Duration::from_millis(20));
    drop(table.open(&b).unwrap());
    let closed = table.close_idle(a_used + Duration::from_secs(600));
    assert_eq!(closed, vec![a.clone()]);
    assert_eq!(table.roots(), vec![b.clone()]);
    assert_eq!(counts.get(), (2, 1));
}

/// With `CCTING_DIR` unset in the test process, the server's own folder is the store's default, `DEFAULT_INDEX_DIR` (key None).
#[test]
fn an_idle_folders_row_closes_and_the_same_roots_row_in_another_folder_stays() {
    let tmp = TempDir::new("proj-idle-folder");
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(counts.clone()), Some(Duration::from_secs(600)))
        .with_opener_in(counting_opener_in(counts.clone(), Arc::new(Mutex::new(Vec::new()))));
    drop(table.open_in(&tmp.path, Some(".ccting-x")).unwrap());
    let x_used = Instant::now();
    std::thread::sleep(Duration::from_millis(20));
    drop(table.open(&tmp.path).unwrap());
    assert_eq!(table.close_idle(x_used + Duration::from_secs(600)), vec![tmp.path.clone()]);
    let folders: Vec<Option<String>> =
        table.table.lock().unwrap().rows.iter().map(|r| r.folder.clone()).collect();
    assert_eq!(folders, [None]);
    assert_eq!(counts.get(), (2, 1));
}

#[test]
fn a_project_in_use_or_a_table_with_no_timeout_closes_nothing() {
    let tmp = TempDir::new("proj-idle-busy");
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(counts.clone()), Some(Duration::ZERO));
    let in_use = table.open(&tmp.path).unwrap();
    assert!(table.close_idle(Instant::now()).is_empty());
    drop(in_use);
    assert_eq!(table.close_idle(Instant::now()), vec![tmp.path.clone()]);
    let never = OpenProjects::new(counting_opener(counts), None);
    drop(never.open(&tmp.path).unwrap());
    let far = Instant::now() + Duration::from_secs(1_000_000);
    assert!(never.close_idle(far).is_empty());
}

#[test]
fn zut_project_pin_idle_keeps_pinned_and_releases_unpinned_peer() {
    let tmp = TempDir::new("pin-idle");
    let (pinned, peer) = (tmp.join("pinned"), tmp.join("peer"));
    std::fs::create_dir_all(&pinned).unwrap();
    std::fs::create_dir_all(&peer).unwrap();
    let pinned_root = std::fs::canonicalize(&pinned).unwrap();
    let peer_root = std::fs::canonicalize(&peer).unwrap();
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(counts.clone()), Some(Duration::from_secs(60)));
    let checked = Arc::new(Mutex::new(Vec::new()));
    let checked_by_check = checked.clone();
    let expected = pinned_root.clone();
    assert!(table.set_pin_check(Arc::new(move |root| {
        checked_by_check.lock().unwrap().push(root.to_path_buf());
        root == expected
    })));
    drop(table.open(&pinned).unwrap());
    drop(table.open(&peer).unwrap());
    assert_eq!(table.close_idle(Instant::now() + Duration::from_secs(60)), vec![peer_root.clone()]);
    assert_eq!(table.roots(), vec![pinned_root.clone()]);
    assert_eq!(counts.get(), (2, 1));
    let mut checked = checked.lock().unwrap().clone();
    checked.sort();
    let mut expected_roots = vec![pinned_root, peer_root];
    expected_roots.sort();
    assert_eq!(checked, expected_roots);
}

#[test]
fn zut_project_pin_check_can_read_roots_without_locking_the_table() {
    let tmp = TempDir::new("pin-reentrant");
    let root = std::fs::canonicalize(&tmp.path).unwrap();
    let table = Arc::new(OpenProjects::new(
        counting_opener(Arc::new(Counts::default())),
        Some(Duration::from_secs(60)),
    ));
    let weak = Arc::downgrade(&table);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let seen_by_check = seen.clone();
    assert!(table.set_pin_check(Arc::new(move |_| {
        *seen_by_check.lock().unwrap() = weak.upgrade().unwrap().roots();
        true
    })));
    drop(table.open(&tmp.path).unwrap());
    assert!(table.close_idle(Instant::now() + Duration::from_secs(60)).is_empty());
    assert_eq!(*seen.lock().unwrap(), vec![root]);
}

#[test]
fn zut_project_pin_unpinned_later_closes_on_the_next_idle_pass() {
    let tmp = TempDir::new("pin-changes");
    let root = std::fs::canonicalize(&tmp.path).unwrap();
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(counts.clone()), Some(Duration::from_secs(60)));
    let pinned = Arc::new(AtomicBool::new(true));
    let pin_check = pinned.clone();
    assert!(table.set_pin_check(Arc::new(move |_| pin_check.load(Ordering::SeqCst))));
    drop(table.open(&tmp.path).unwrap());
    let now = Instant::now() + Duration::from_secs(60);
    assert!(table.close_idle(now).is_empty());
    pinned.store(false, Ordering::SeqCst);
    assert_eq!(table.close_idle(now), vec![root]);
    assert!(table.roots().is_empty());
    assert_eq!(counts.get(), (1, 1));
}

#[test]
fn zut_project_pin_release_closes_a_recorded_pinned_row() {
    let tmp = TempDir::new("pin-release");
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(counts.clone()), Some(Duration::from_secs(60)));
    assert!(table.set_pin_check(Arc::new(|_| true)));
    drop(table.open(&tmp.path).unwrap());
    assert!(table.close_idle(Instant::now() + Duration::from_secs(60)).is_empty());
    assert!(table.release(&tmp.path));
    assert!(table.roots().is_empty());
    assert_eq!(counts.get(), (1, 1));
}

#[test]
fn zut_project_pin_close_all_closes_a_recorded_pinned_row() {
    let tmp = TempDir::new("pin-close-all");
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(counts.clone()), Some(Duration::from_secs(60)));
    assert!(table.set_pin_check(Arc::new(|_| true)));
    drop(table.open(&tmp.path).unwrap());
    assert!(table.close_idle(Instant::now() + Duration::from_secs(60)).is_empty());
    table.close_all();
    assert!(table.roots().is_empty());
    assert_eq!(counts.get(), (1, 1));
}

#[test]
fn zut_project_pin_no_check_still_closes_an_idle_row() {
    let tmp = TempDir::new("pin-default");
    let root = std::fs::canonicalize(&tmp.path).unwrap();
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(counts.clone()), Some(Duration::from_secs(60)));
    drop(table.open(&tmp.path).unwrap());
    assert_eq!(table.close_idle(Instant::now() + Duration::from_secs(60)), vec![root]);
    assert!(table.roots().is_empty());
    assert_eq!(counts.get(), (1, 1));
}

#[test]
fn idle_status_closes_only_after_its_reader_leaves_without_releasing_a_root() {
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(counts.clone()), Some(Duration::ZERO))
        .with_status_opener(counting_status_opener(counts.clone()))
        .with_release_hook_in(Arc::new(|_, _| panic!()));
    let reader = table.open_status_in(std::path::Path::new("/status"), None, None).unwrap();
    assert!(table.close_idle(Instant::now()).is_empty());
    drop(reader);
    assert_eq!(counts.get(), (1, 0));
    assert!(table.close_idle(Instant::now()).is_empty());
    assert_eq!(counts.get(), (1, 1));
}

#[test]
fn idle_status_without_a_tool_row_respects_the_root_pin() {
    let counts = Arc::new(Counts::default());
    let table = Arc::new(OpenProjects::new(counting_opener(Arc::default()), Some(Duration::ZERO))
        .with_status_opener(counting_status_opener(counts.clone())));
    let weak = Arc::downgrade(&table);
    let pinned = Arc::new(AtomicBool::new(true));
    let check = pinned.clone();
    assert!(table.set_pin_check(Arc::new(move |root| {
        assert!(weak.upgrade().unwrap().table.try_lock().is_ok());
        assert!(root.ends_with("status"));
        check.load(Ordering::SeqCst)
    })));
    drop(table.open_status_in(std::path::Path::new("/status"), None, None).unwrap());
    table.close_idle(Instant::now());
    assert_eq!(counts.get(), (1, 0));
    pinned.store(false, Ordering::SeqCst);
    table.close_idle(Instant::now());
    assert_eq!(counts.get(), (1, 1));
}
