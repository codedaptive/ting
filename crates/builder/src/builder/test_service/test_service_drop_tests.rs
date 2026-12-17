// codechi:test zit
use std::sync::{mpsc, Arc, Mutex, Weak};

use super::super::builder_test_support::{indexed_repo, recorded, LIMIT, LONG};
use super::super::hold_root::hold_root;
use super::super::service_shared::ServiceShared;
use super::super::BuilderService;
use super::TestService;
use super::super::builder_test_support::default_key;

mod integration {
    use super::*;

    #[test]
    fn rit_teardown_waits_for_a_running_jobs_end_before_removing_its_tree_on_success_and_unwind() {
        // Residual limit: a job running 60 s after stop returns (Drop's own stop grants grace first) fails and may outlive its
        // tree. This job waits on the stop condition itself, so its end is deterministic, with no sleep or timeout delay.
        for panics in [false, true] {
            let (send, take) = mpsc::channel();
            let outcome = std::panic::catch_unwind(move || {
                let root = indexed_repo("service-end-event-repo");
                let mut fixture = recorded("service-end-event", LONG);
                let shared: Arc<Mutex<Option<Weak<ServiceShared>>>> = Arc::default();
                let for_job = shared.clone();
                let path = root.to_path_buf();
                let key = root.to_string_lossy().into_owned();
                let (began, starting) = mpsc::channel();
                let (ended, ending) = mpsc::channel();
                fixture.options.job_log = Arc::new(move |line: &str| {
                    if line.contains(" job start catch-up ") {
                        began.send(()).unwrap();
                        let shared = for_job.lock().unwrap().as_ref().unwrap().upgrade().unwrap();
                        let mut state = shared.lock();
                        while !state.stopping {
                            state = shared.wait(state, LIMIT);
                        }
                        // The end callback is the final write under test; discard the fixture's hold so the job need not
                        // rebuild a search sidecar. Drop it outside the state lock because it owns a watcher.
                        let hold = state.holds.remove(&default_key(&key));
                        drop(state);
                        drop(hold);
                    } else if line.contains(" job end catch-up ") {
                        std::fs::write(path.join("runner-ended"), "done").unwrap();
                        ended.send(()).unwrap();
                    }
                });
                let service = TestService(BuilderService::start(fixture.options.clone()).unwrap());
                *shared.lock().unwrap() = Some(Arc::downgrade(&service.shared));
                hold_root(&service.shared, &root, None);
                starting.recv_timeout(LONG).expect("catch-up is running before teardown");
                send.send((root.to_path_buf(), ending)).unwrap();
                if panics {
                    panic!("exercise service teardown while a job is running");
                }
            });
            assert_eq!(outcome.is_err(), panics);
            let (path, ending) = take.recv().unwrap();
            ending.try_recv().expect("the job ended while its tree was still owned");
            assert!(!path.exists(), "teardown must precede directory removal");
        }
    }
}
