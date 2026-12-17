// codechi:test rit
use super::test_opener::{counting_opener, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::sync::Arc;
use std::time::Duration;

#[test]
fn release_closes_a_held_project_by_any_spelling_and_a_later_open_reopens_it() {
    let tmp = TempDir::new("proj-release");
    let a = tmp.join("a");
    std::fs::create_dir_all(&a).unwrap();
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(counts.clone()), None);
    drop(table.open(&a).unwrap());
    assert!(table.release(&a.join("x/..")));
    assert_eq!(counts.get(), (1, 1));
    assert!(table.roots().is_empty());
    assert!(!table.release(&a));
    drop(table.open(&a).unwrap());
    assert_eq!(counts.get(), (2, 1));
}

#[test]
fn release_waits_for_a_call_still_using_the_project() {
    let tmp = TempDir::new("proj-release-busy");
    let counts = Arc::new(Counts::default());
    let table = Arc::new(OpenProjects::new(counting_opener(counts.clone()), None));
    let in_use = table.open(&tmp.path).unwrap();
    let releaser = {
        let (table, root) = (table.clone(), tmp.path.clone());
        std::thread::spawn(move || table.release(&root))
    };
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(counts.get(), (1, 0), "closed while a call held it");
    drop(in_use);
    assert!(releaser.join().unwrap());
    assert_eq!(counts.get(), (1, 1));
}
