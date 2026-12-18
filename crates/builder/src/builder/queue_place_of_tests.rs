// codechi:test zit
use super::builder_test_support::idle_shared;
use super::queue_place_of::queue_place_of;
use super::QueuePlace;
use crate::JobKind;

mod integration {
    use super::*;

    #[test]
    fn zit_queue_place_of_tracks_the_root_and_folder_through_lease() {
        let (shared, _recorded) = idle_shared("queue-place-of");
        let folder = Some("cg-alt");
        {
            let mut state = shared.lock();
            state.queue.enqueue(JobKind::ColdBuild, "/one", None, &[]).unwrap();
            state.queue.lease_next().unwrap();
            state.queue.enqueue(JobKind::ColdBuild, "/four", None, &[]).unwrap();
            state.queue.enqueue(JobKind::ColdBuild, "/two", folder, &[]).unwrap();
            let rebuild = state.queue.enqueue(JobKind::ColdBuild, "/three", None, &[]).unwrap();
            state.rebuild_jobs.insert(rebuild);
        }
        for (root, folder, expected) in [
            ("/three", None, QueuePlace::NotQueued),
            ("/two", None, QueuePlace::NotQueued),
            ("/one", None, QueuePlace::Running),
            ("/four", None, QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 0 }),
            ("/two", folder, QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 1 }),
        ] {
            assert_eq!(queue_place_of(&shared, root, folder), expected, "{root} {folder:?}");
        }
    }
}
