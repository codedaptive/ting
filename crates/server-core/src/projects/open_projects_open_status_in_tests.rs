// codechi:test zut
use super::test_opener::{counting_opener, counting_status_opener, Counts};
use super::OpenProjects;
use std::path::Path;
use std::sync::Arc;

#[test]
fn status_reuses_only_its_own_current_open() {
    let counts = Arc::new(Counts::default());
    let hooks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let told = hooks.clone();
    let projects = OpenProjects::new(counting_opener(counts.clone()), None)
        .with_status_opener(counting_status_opener(counts.clone()))
        .with_open_hook(Arc::new(move |_, _| {
            told.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }));
    let held = Path::new("/held");
    let first = projects.open_status_in(held, None).unwrap().unwrap();
    let second = projects.open_status_in(held, None).unwrap().unwrap();
    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(counts.get(), (1, 0));
    assert_eq!(hooks.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert!(projects.roots().is_empty());
    let shared = projects.open_in(held, None).unwrap();
    assert!(!Arc::ptr_eq(&first, &shared));
    assert_eq!(projects.roots(), [held.to_path_buf()]);
    assert_eq!(counts.get(), (2, 0));
}

#[test]
fn a_changed_stamp_reopens_status() {
    use std::sync::atomic::{AtomicUsize, Ordering};

    let counts = Arc::new(Counts::default());
    let stamp = Arc::new(AtomicUsize::new(0));
    let current = stamp.clone();
    let projects = OpenProjects::new(Arc::new(|_| panic!()), None)
        .with_project_stamp(Arc::new(move |_, _| current.load(Ordering::SeqCst).to_string()))
        .with_status_opener(counting_status_opener(counts.clone()));
    let read = || projects.open_status_in(Path::new("/held"), None).unwrap().unwrap();
    let first = read();
    assert!(Arc::ptr_eq(&first, &read()));
    assert_eq!(counts.get(), (1, 0));
    stamp.store(1, Ordering::SeqCst);
    let second = read();
    assert!(!Arc::ptr_eq(&first, &second));
    assert_eq!(counts.get(), (2, 0));
}
