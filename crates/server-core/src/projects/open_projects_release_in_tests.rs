// codechi:test zut
use super::test_opener::{counting_opener, counting_status_opener, counting_opener_in, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::sync::{Arc, Mutex};

#[test]
fn release_in_closes_only_its_root_and_folders_row() {
    let tmp = TempDir::new("proj-release-in");
    let counts = Arc::new(Counts::default());
    let table = OpenProjects::new(counting_opener(counts.clone()), None)
        .with_opener_in(counting_opener_in(counts.clone(), Arc::new(Mutex::new(Vec::new()))));
    drop(table.open(&tmp.path).unwrap());
    drop(table.open_in(&tmp.path, Some(".ccting-x")).unwrap());
    assert!(table.release_in(&tmp.path, Some(".ccting-x")));
    assert!(!table.release_in(&tmp.path, Some(".ccting-x")));
    assert_eq!(counts.get(), (2, 1));
    let folders: Vec<Option<String>> =
        table.table.lock().unwrap().rows.iter().map(|r| r.folder.clone()).collect();
    assert_eq!(folders, [None]);
    assert!(table.release(&tmp.path));
    assert_eq!(counts.get(), (2, 2));
}

#[test]
fn zero_bound_releases_while_the_status_reader_is_held() {
    let counts = Arc::new(Counts::default());
    let projects = OpenProjects::new(counting_opener(Arc::default()), None)
        .with_status_opener(counting_status_opener(counts.clone()))
        .with_status_read_bound(std::time::Duration::ZERO);
    let root = std::path::Path::new("/release");
    let reader = projects.open_status_in(root, None, None).unwrap().unwrap();
    assert!(!projects.release_in(root, None));
    assert_eq!(counts.get(), (1, 0));
    drop(reader);
    assert_eq!(counts.get(), (1, 1));
}
