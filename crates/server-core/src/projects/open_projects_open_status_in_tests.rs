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

mod integration {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Mutex};

    fn blocked_first_open(counts: Arc<Counts>) -> (OpenProjects, mpsc::Receiver<()>, mpsc::Sender<()>) {
        let (entered, ready) = mpsc::channel();
        let (release, wait) = mpsc::channel();
        let wait = Mutex::new(wait);
        let first = AtomicBool::new(true);
        let open = counting_opener(counts);
        let blocked: super::super::ProjectOpener = Arc::new(move |root| {
            if first.swap(false, Ordering::SeqCst) {
                entered.send(()).unwrap();
                let _ = wait.lock().unwrap().recv();
            }
            open(root)
        });
        let projects = OpenProjects::new(blocked.clone(), None)
            .with_status_opener(Arc::new(move |root, _| blocked(root)));
        (projects, ready, release)
    }

    #[test]
    fn private_reads_answer_during_a_shared_open() {
        let (projects, ready, release) = blocked_first_open(Arc::default());
        let a = Path::new("/a");
        std::thread::scope(|scope| {
            scope.spawn(|| projects.open_in(a, None).unwrap());
            ready.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
            let (send, answers) = mpsc::channel();
            let table = &projects;
            scope.spawn(move || {
                for root in [a, Path::new("/b")] {
                    let reader = table.open_status_in(root, None).unwrap().unwrap();
                    send.send(reader.root().to_path_buf()).unwrap();
                }
            });
            let results = [(); 2].map(|_| answers.recv_timeout(std::time::Duration::from_secs(30)));
            release.send(()).unwrap();
            assert_eq!(results, [Ok(a.to_path_buf()), Ok("/b".into())]);
        });
    }

    #[test]
    fn a_fence_rejects_both_in_flight_and_new_private_opens() {
        let counts = Arc::new(Counts::default());
        let (projects, ready, release) = blocked_first_open(counts.clone());
        let root = Path::new("/a");
        std::thread::scope(|scope| {
            let opening = scope.spawn(|| projects.open_status_in(root, None));
            ready.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
            let (lift, wait) = mpsc::channel::<()>();
            let table = &projects;
            let counts = &counts;
            let work = scope.spawn(move || {
                table.release_fenced_in(root, None, || {
                    let at_start = counts.get();
                    let rejected = table.open_status_in(root, None).unwrap().is_none();
                    let _ = wait.recv();
                    (at_start, rejected)
                })
            });
            while !projects.is_fenced_in(root, None) {
                std::thread::yield_now();
            }
            release.send(()).unwrap();
            assert!(opening.join().unwrap().unwrap().is_none());
            drop(lift);
            assert_eq!(work.join().unwrap(), ((1, 1), true));
            assert!(projects.open_status_in(root, None).unwrap().is_some());
            assert_eq!(counts.get(), (2, 1));
        });
    }
}
