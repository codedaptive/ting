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
    let transient = projects.peek_in(root, None).unwrap().unwrap();
    assert!(transient.root().ends_with("peek"));
    assert_eq!(counts.get(), (1, 0));
    assert_eq!(hooks.load(Ordering::SeqCst), 0);
    assert!(projects.roots().is_empty());

    let held = projects.open_in(root, None).unwrap();
    assert_eq!(hooks.load(Ordering::SeqCst), 1);
    assert!(Arc::ptr_eq(&held, &projects.peek_in(root, None).unwrap().unwrap()));
    assert_eq!(counts.get(), (2, 0));
    assert_eq!(hooks.load(Ordering::SeqCst), 1);
}

#[test]
fn peek_returns_none_before_the_fence_lifts() {
    use std::sync::mpsc;
    use std::time::Duration;

    let projects = OpenProjects::new(counting_opener(Arc::default()), None);
    let root = Path::new("/peek");
    std::thread::scope(|scope| {
        let (ready, held) = mpsc::channel();
        let (lift, wait) = mpsc::channel();
        let (send, result) = mpsc::channel();
        let table = &projects;
        scope.spawn(move || table.release_fenced_in(root, None, || {
            ready.send(()).unwrap();
            let _ = wait.recv();
        }));
        held.recv().unwrap();
        scope.spawn(move || send.send(table.peek_in(root, None).unwrap().is_none()).unwrap());
        let answer = result.recv_timeout(Duration::from_secs(2));
        lift.send(()).unwrap();
        assert_eq!(answer, Ok(true));
    });
}

#[test]
fn a_peek_open_in_flight_holds_no_table_lock() {
    use std::sync::{mpsc, Mutex};
    use std::time::Duration;

    const LIMIT: Duration = Duration::from_secs(30);
    let counts = Arc::new(Counts::default());
    let open = counting_opener(counts.clone());
    let (entered, held) = mpsc::channel();
    let (release, wait) = mpsc::channel::<()>();
    let wait = Mutex::new(wait);
    let projects = OpenProjects::new(
        Arc::new(move |root: &Path| {
            if root.ends_with("a") {
                entered.send(()).unwrap();
                let _ = wait.lock().unwrap().recv_timeout(LIMIT);
            }
            open(root)
        }),
        None,
    );
    let (a, b) = (Path::new("/peek/a"), Path::new("/peek/b"));
    std::thread::scope(|scope| {
        let table = &projects;
        let peek = scope.spawn(move || table.peek_in(a, None).unwrap().unwrap());
        held.recv_timeout(LIMIT).unwrap();
        let (send, answers) = mpsc::channel();
        scope.spawn(move || {
            let other = table.open_in(b, None).unwrap();
            send.send((other.root().to_path_buf(), table.roots())).unwrap();
        });
        let answer = answers.recv_timeout(LIMIT);
        release.send(()).unwrap();
        assert_eq!(answer, Ok((b.to_path_buf(), vec![b.to_path_buf()])));
        assert!(peek.join().unwrap().root().ends_with("a"));
    });
    assert_eq!(counts.get(), (2, 1));
}
