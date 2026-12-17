// codechi:test rit
use super::test_opener::{counting_opener, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[test]
fn zut_project_pin_asks_once_per_idle_unused_root_without_the_table_lock() {
    let tmp = TempDir::new("pin-ask");
    let (a, b, busy) = (tmp.join("a"), tmp.join("b"), tmp.join("busy"));
    for dir in [&a, &b, &busy] {
        std::fs::create_dir_all(dir).unwrap();
    }
    let (a_root, b_root) = (
        std::fs::canonicalize(&a).unwrap(),
        std::fs::canonicalize(&b).unwrap(),
    );
    let table = Arc::new(OpenProjects::new(
        counting_opener(Arc::new(Counts::default())),
        Some(Duration::from_secs(60)),
    ));
    let weak = Arc::downgrade(&table);
    let asked = Arc::new(Mutex::new(Vec::new()));
    let asked_by_check = asked.clone();
    let pinned = a_root.clone();
    assert!(table.set_pin_check(Arc::new(move |root| {
        let unlocked = weak.upgrade().unwrap().table.try_lock().is_ok();
        asked_by_check.lock().unwrap().push((root.to_path_buf(), unlocked));
        root == pinned
    })));
    drop(table.open(&a).unwrap());
    drop(table.open(&b).unwrap());
    let _in_use = table.open(&busy).unwrap();
    let answers = table
        .ask_pin_check(Instant::now() + Duration::from_secs(60), Duration::from_secs(60))
        .unwrap();
    let expected: HashMap<_, _> = [(a_root.clone(), true), (b_root.clone(), false)].into();
    assert_eq!(answers, expected);
    let mut asked = asked.lock().unwrap().clone();
    asked.sort();
    assert_eq!(asked, vec![(a_root, true), (b_root, true)]);
}

#[test]
fn zut_project_pin_no_check_asks_nothing() {
    let tmp = TempDir::new("pin-ask-none");
    let table = OpenProjects::new(
        counting_opener(Arc::new(Counts::default())),
        Some(Duration::from_secs(60)),
    );
    drop(table.open(&tmp.path).unwrap());
    assert_eq!(
        table.ask_pin_check(Instant::now() + Duration::from_secs(60), Duration::from_secs(60)),
        None
    );
}
