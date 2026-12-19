// codechi:test zut
use super::test_opener::{Counts, counting_opener};
use super::OpenProjects;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;
use std::sync::atomic::{AtomicUsize, Ordering};

#[test]
fn a_peeked_root_is_kept_and_its_first_open_runs_the_hook_once() {
    let counts = Arc::new(Counts::default());
    let hooks = Arc::new(AtomicUsize::new(0));
    let recorded = hooks.clone();
    let projects = OpenProjects::new(counting_opener(counts.clone()), None)
        .with_open_hook(Arc::new(move |_| {
            recorded.fetch_add(1, Ordering::SeqCst);
        }));
    let root = Path::new("/peek");
    let peeked = projects.peek_in(root, None).unwrap().unwrap();
    assert!(peeked.root().ends_with("peek"));
    assert_eq!(counts.get(), (1, 0));
    assert_eq!(hooks.load(Ordering::SeqCst), 0);
    assert_eq!(projects.roots(), vec![PathBuf::from("/peek")]);

    let held = projects.open_in(root, None).unwrap();
    assert_eq!(hooks.load(Ordering::SeqCst), 1);
    assert!(Arc::ptr_eq(&held, &peeked));
    assert_eq!(counts.get(), (1, 0));
    assert!(Arc::ptr_eq(&held, &projects.open_in(root, None).unwrap()));
    assert!(Arc::ptr_eq(&held, &projects.peek_in(root, None).unwrap().unwrap()));
    assert_eq!(counts.get(), (1, 0));
    assert_eq!(hooks.load(Ordering::SeqCst), 1);
}

#[test]
fn peek_returns_none_before_the_fence_lifts() {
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

const LIMIT: Duration = Duration::from_secs(30);

fn blocking_opener(counts: Arc<Counts>) -> (OpenProjects, mpsc::Receiver<()>, mpsc::Sender<()>) {
    let open = counting_opener(counts);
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
    (projects, held, release)
}

#[test]
fn two_peeks_on_an_unopened_root_open_it_once() {
    let counts = Arc::new(Counts::default());
    let (projects, held, release) = blocking_opener(counts.clone());
    let root = Path::new("/peek/a");
    std::thread::scope(|scope| {
        let first = scope.spawn(|| projects.peek_in(root, None).unwrap().unwrap());
        held.recv_timeout(LIMIT).unwrap();
        let (started, ready) = mpsc::channel();
        let table = &projects;
        let second = scope.spawn(move || {
            started.send(()).unwrap();
            table.peek_in(root, None).unwrap().unwrap()
        });
        ready.recv_timeout(LIMIT).unwrap();
        release.send(()).unwrap();
        drop(release);
        assert!(Arc::ptr_eq(&first.join().unwrap(), &second.join().unwrap()));
    });
    assert_eq!(counts.get(), (1, 0));
    assert_eq!(projects.roots(), vec![PathBuf::from("/peek/a")]);
}

#[test]
fn a_peek_open_in_flight_holds_no_table_lock() {
    let counts = Arc::new(Counts::default());
    let (projects, held, release) = blocking_opener(counts.clone());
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
    assert_eq!(counts.get(), (2, 0));
}

#[test]
fn peek_in_reopens_a_changed_row_and_defers_the_hook_until_open() {
    let counts = Arc::new(Counts::default());
    let hooks = Arc::new(AtomicUsize::new(0));
    let stamp = Arc::new(Mutex::new(String::from("a")));
    let projects = super::test_opener::stamped_projects(counts.clone(), hooks.clone(), stamp.clone());
    let root = Path::new("/overlay");
    projects.open_in(root, None).unwrap();
    assert_eq!(hooks.load(Ordering::SeqCst), 1);
    *stamp.lock().unwrap() = "b".into();
    projects.peek_in(root, None).unwrap().unwrap();
    assert_eq!(counts.get(), (2, 1));
    assert_eq!(hooks.load(Ordering::SeqCst), 1);
    projects.open_in(root, None).unwrap();
    assert_eq!(counts.get(), (2, 1));
    assert_eq!(hooks.load(Ordering::SeqCst), 2);
}
