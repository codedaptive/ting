// codechi:test zut
use super::test_opener::{counting_opener, counting_status_opener, Counts};
use super::OpenProjects;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
fn status_reuses_only_its_own_current_open() {
    for (stored, asked, reuse, status_opens, total_opens) in [
        (Some("a"), Some("a"), true, 1, 2),
        (Some("a"), Some("b"), false, 2, 3),
        (None, None, false, 2, 3),
        (Some("a"), None, false, 2, 3),
        (None, Some("a"), false, 2, 3),
    ] {
        let counts = Arc::new(Counts::default());
        let hooks = Arc::new(AtomicUsize::new(0));
        let told = hooks.clone();
        let projects = OpenProjects::new(counting_opener(counts.clone()), None)
            .with_status_opener(counting_status_opener(counts.clone()))
            .with_open_hook(Arc::new(move |_, _| {
                told.fetch_add(1, Ordering::SeqCst);
            }));
        let held = Path::new("/held");
        let read = |stamp: Option<&str>| {
            projects.open_status_in(held, None, stamp.map(String::from)).unwrap().unwrap()
        };
        let first = read(stored);
        let second = read(asked);
        assert_eq!(Arc::ptr_eq(&first, &second), reuse, "{stored:?} -> {asked:?}");
        assert_eq!(counts.get(), (status_opens, 0));
        assert_eq!(hooks.load(Ordering::SeqCst), 0);
        assert!(projects.roots().is_empty());
        let shared = projects.open_in(held, None).unwrap();
        assert!(!Arc::ptr_eq(&second, &shared));
        assert_eq!(projects.roots(), [held.to_path_buf()]);
        assert_eq!(counts.get(), (total_opens, 0));
    }
}
