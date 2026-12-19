// codechi:test rit
use super::test_opener::{counting_opener, counting_status_opener, counting_opener_in, Counts};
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

#[test]
fn fenced_work_sees_the_private_reader_closed() {
    let counts = Arc::new(Counts::default());
    let projects = OpenProjects::new(counting_opener(counts.clone()), None)
        .with_status_opener(counting_status_opener(counts.clone()))
        .with_status_read_bound(std::time::Duration::from_secs(3600));
    let root = std::path::Path::new("/release");
    let reader = projects.open_status_in(root, None).unwrap().unwrap();
    std::thread::scope(|scope| {
        let work = scope.spawn(|| projects.release_fenced_in(root, None, || counts.get()));
        wait_for_release(&projects, root, &work);
        assert!(!work.is_finished());
        drop(reader);
        assert_eq!(work.join().unwrap(), (1, 1));
    });
}

fn wait_for_release<T>(projects: &OpenProjects, root: &std::path::Path, work: &std::thread::ScopedJoinHandle<'_, T>) {
    let id = (root.to_path_buf(), None);
    loop {
        let table = projects.table.lock().unwrap();
        if table.releasing.contains(&id) && !table.status.iter().any(|entry| entry.id == id) {
            return;
        }
        drop(table);
        assert!(!work.is_finished());
        std::thread::yield_now();
    }
}

#[test]
fn a_status_arriving_during_a_release_does_not_extend_it() {
    let counts = Arc::new(Counts::default());
    let projects = OpenProjects::new(counting_opener(counts.clone()), None)
        .with_status_opener(counting_status_opener(counts.clone()))
        .with_status_read_bound(std::time::Duration::from_secs(3600));
    let root = std::path::Path::new("/release");
    let reader = projects.open_status_in(root, None).unwrap().unwrap();
    std::thread::scope(|scope| {
        let work = scope.spawn(|| projects.release_in(root, None));
        wait_for_release(&projects, root, &work);
        assert!(projects.open_status_in(root, None).unwrap().is_none());
        assert_eq!(counts.get(), (1, 0));
        drop(reader);
        assert!(!work.join().unwrap());
        assert_eq!(counts.get(), (1, 1));
    });
}

#[test]
fn zero_bound_releases_while_the_status_reader_is_held() {
    let counts = Arc::new(Counts::default());
    let projects = OpenProjects::new(counting_opener(Arc::default()), None)
        .with_status_opener(counting_status_opener(counts.clone()))
        .with_status_read_bound(std::time::Duration::ZERO);
    let root = std::path::Path::new("/release");
    let reader = projects.open_status_in(root, None).unwrap().unwrap();
    assert!(!projects.release_in(root, None));
    assert_eq!(counts.get(), (1, 0));
    drop(reader);
    assert_eq!(counts.get(), (1, 1));
}
