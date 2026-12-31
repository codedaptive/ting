// codechi:test zit
mod integration {
    use super::super::test_opener::{counting_opener, counting_status_opener, Counts};
    use super::super::OpenProjects;
    use std::sync::Arc;

    #[test]
    fn fenced_work_sees_the_private_reader_closed() {
        let counts = Arc::new(Counts::default());
        let projects = OpenProjects::new(counting_opener(counts.clone()), None)
            .with_status_opener(counting_status_opener(counts.clone()))
            .with_status_read_bound(std::time::Duration::from_secs(3600));
        let root = std::path::Path::new("/release");
        let reader = projects.open_status_in(root, None, None).unwrap().unwrap();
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
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
        loop {
            let table = projects.table.lock().unwrap();
            if table.releasing.contains(&id) && !table.status.iter().any(|entry| entry.id == id) {
                return;
            }
            drop(table);
            assert!(!work.is_finished());
            assert!(std::time::Instant::now() < deadline, "the release did not start within 60 s");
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
        let reader = projects.open_status_in(root, None, None).unwrap().unwrap();
        std::thread::scope(|scope| {
            let work = scope.spawn(|| projects.release_in(root, None));
            wait_for_release(&projects, root, &work);
            assert!(projects.open_status_in(root, None, None).unwrap().is_none());
            assert_eq!(counts.get(), (1, 0));
            drop(reader);
            assert!(!work.join().unwrap());
            assert_eq!(counts.get(), (1, 1));
        });
    }
}
