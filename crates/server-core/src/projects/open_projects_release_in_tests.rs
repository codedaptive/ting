// codechi:test rit
use super::test_opener::{counting_opener, counting_opener_in, Counts};
use super::OpenProjects;
use ::shared::test_repo::TempDir;
use std::sync::{Arc, Mutex};

/// With `CCTING_DIR` unset in the test process, the server's own folder is the store's default, `DEFAULT_INDEX_DIR`.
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
