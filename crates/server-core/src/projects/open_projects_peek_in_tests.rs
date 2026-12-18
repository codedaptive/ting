// codechi:test zut
use super::test_opener::{Counts, counting_opener};
use super::OpenProjects;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn peek_neither_runs_nor_suppresses_the_open_hook() {
    let counts = Arc::new(Counts::default());
    let hooks = Arc::new(AtomicUsize::new(0));
    let recorded = hooks.clone();
    let projects = OpenProjects::new(counting_opener(counts.clone()), None)
        .with_open_hook(Arc::new(move |_| {
            recorded.fetch_add(1, Ordering::SeqCst);
        }));
    let root = Path::new("/peek");
    let transient = projects.peek_in(root, None).unwrap();
    assert!(transient.root().ends_with("peek"));
    assert_eq!(counts.get(), (1, 0));
    assert_eq!(hooks.load(Ordering::SeqCst), 0);
    assert!(projects.roots().is_empty());

    let held = projects.open_in(root, None).unwrap();
    assert_eq!(hooks.load(Ordering::SeqCst), 1);
    assert!(Arc::ptr_eq(&held, &projects.peek_in(root, None).unwrap()));
    assert_eq!(counts.get(), (2, 0));
    assert_eq!(hooks.load(Ordering::SeqCst), 1);
}
