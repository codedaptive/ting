// codechi:test zit
mod integration {
    use std::path::Path;

    use super::super::builder_test_support::idle_shared;
    use super::super::hold_key::HoldKey;
    use super::super::queue_catch_up::queue_catch_up;
    use crate::{JobKind, Runner};

    #[test]
    fn joins_only_a_waiting_catch_up_of_the_same_root_and_folder() {
        let key = HoldKey::of(Path::new("/r"), Some("cg-alt"));
        for (root, folder, running, join, count) in [
            ("/r", Some("cg-alt"), false, true, 1),
            ("/r", Some("cg-alt"), true, false, 1),
            ("/other", Some("cg-alt"), false, false, 2),
            ("/r", None, false, false, 2),
        ] {
            let (shared, _recorded) = idle_shared("queue-catch-up");
            let mut state = shared.lock();
            let prior = HoldKey::of(Path::new(root), folder);
            let first = state.queue.enqueue(JobKind::CatchUp, &prior.root, prior.folder.as_deref(), &[]).unwrap();
            if running {
                state.queue.lease(Runner::Second).unwrap();
            }
            let id = queue_catch_up(&mut state, &key).unwrap();
            assert_eq!(id == first, join, "{root} {folder:?} running={running}");
            let waiting = state.queue.state().waiting;
            assert_eq!(waiting.len(), count);
            assert!(waiting.iter().any(|job| job.id == id && job.root == key.root && job.folder == key.folder));
        }
    }
}
