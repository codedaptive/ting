// codechi:test zit
use super::test_opener::{counting_opener, Counts};
use super::OpenProjects;
use std::path::Path;
use std::sync::Arc;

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
            .with_status_opener(Arc::new(move |root, _| Ok(blocked(root)?)));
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
                    let reader = table.open_status_in(root, None, None).unwrap().unwrap();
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
            let opening = scope.spawn(|| projects.open_status_in(root, None, None));
            ready.recv_timeout(std::time::Duration::from_secs(30)).unwrap();
            let (lift, wait) = mpsc::channel::<()>();
            let table = &projects;
            let counts = &counts;
            let work = scope.spawn(move || {
                table.release_fenced_in(root, None, || {
                    let at_start = counts.get();
                    let rejected = table.open_status_in(root, None, None).unwrap().is_none();
                    let _ = wait.recv();
                    (at_start, rejected)
                })
            });
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
            while !projects.is_fenced_in(root, None) {
                if std::time::Instant::now() >= deadline {
                    let _ = release.send(());
                    panic!("the fence did not go up within 60 s");
                }
                std::thread::yield_now();
            }
            release.send(()).unwrap();
            assert!(opening.join().unwrap().unwrap().is_none());
            drop(lift);
            assert_eq!(work.join().unwrap(), ((1, 1), true));
            assert!(projects.open_status_in(root, None, None).unwrap().is_some());
            assert_eq!(counts.get(), (2, 1));
        });
    }
}
