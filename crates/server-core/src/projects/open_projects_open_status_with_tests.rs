// codechi:test zut
use super::test_opener::{counting_opener, counting_status_opener, Counts};
use super::OpenProjects;
use std::path::Path;
use std::sync::{mpsc::sync_channel, Arc};
use std::time::Duration;

#[test]
fn open_status_with_keeps_only_a_free_uncancelled_open() {
    let opens = Arc::new(Counts::default());
    let handles = Arc::new(Counts::default());
    let open_handle = counting_opener(handles.clone());
    let projects = OpenProjects::new(counting_opener(opens.clone()), None)
        .with_status_opener(counting_status_opener(opens.clone()))
        .with_status_read_bound(Duration::ZERO);
    let held = Path::new("/held");
    let handle = open_handle(held).unwrap();
    let value = projects.open_status_with(held, None, || (1, Some(handle.clone())));
    assert_eq!(value, 1, "free");
    assert_eq!(Arc::strong_count(&handle), 2);
    let opened = projects.open_status_in(held, None, None).unwrap().unwrap();
    assert!(!Arc::ptr_eq(&handle, &opened));
    assert_eq!(opens.get(), (1, 0));

    let value = projects.open_status_with(held, None, || (2, Some(open_handle(held).unwrap())));
    assert_eq!(value, 2, "already held");
    assert_eq!(handles.get(), (2, 1), "the second handle closed");

    let root = Path::new("/released");
    let value = projects.open_status_with(root, None, || {
        let handle = open_handle(root).unwrap();
        std::thread::scope(|scope| {
            let (released, done) = sync_channel(0);
            let projects = &projects;
            scope.spawn(move || {
                projects.release_in(root, None);
                released.send(()).unwrap();
            });
            done.recv().unwrap();
        });
        (3, Some(handle))
    });
    assert_eq!(value, 3, "released during the open");
    assert_eq!(handles.get(), (3, 2), "the cancelled handle closed");
    let _fresh = projects.open_status_in(root, None, None).unwrap().unwrap();
    assert_eq!(opens.get(), (2, 0), "status opens anew");
}
