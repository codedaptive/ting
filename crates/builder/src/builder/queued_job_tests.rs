// codechi:test rit
use super::builder_test_support::{default_key, idle_shared};
use super::hold_key::HoldKey;
use super::queued_job::queued_job;
use crate::JobKind;

mod integration {
    use super::*;
    use super::super::builder_test_support::{layered_repo, repo};
    use super::super::queue_place_of::queue_place_of;
    use super::super::QueuePlace;

    #[test]
    fn zit_queued_job_finds_only_the_keys_cold_build() {
        let key = default_key("/r");
        let alt = HoldKey { root: "/r".into(), folder: Some("cg-alt".into()) };

        let rows: [(&str, JobKind, &HoldKey, bool, bool); 6] = [
            ("cold-build-waiting", JobKind::ColdBuild, &key, false, true),
            ("cold-build-running", JobKind::ColdBuild, &key, true, true),
            ("open-of-the-key", JobKind::Open, &key, false, false),
            ("sync-of-the-key", JobKind::Sync, &key, false, false),
            ("cold-build-of-another-root", JobKind::ColdBuild, &default_key("/other"), false, false),
            ("cold-build-in-another-folder", JobKind::ColdBuild, &alt, false, false),
        ];
        for (name, kind, job_key, running, found) in rows {
            let (shared, _) = idle_shared(&format!("queued-job-{name}"));
            let mut state = shared.lock();
            let id = state.queue.enqueue(kind, &job_key.root, job_key.folder.as_deref(), &[]).unwrap();
            if running {
                assert_eq!(state.queue.lease_next().map(|job| job.id), Some(id.clone()), "{name}: leased");
            }
            assert_eq!(queued_job(&state, &key), found.then_some(id), "{name}");
        }
    }

    #[test]
    fn zit_only_a_waiting_layer_open_has_a_layer_build_place() {
        for (name, layered, running, expected) in [
            ("layer", true, false, QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 0 }),
            ("running", true, true, QueuePlace::NotQueued),
            ("ordinary", false, false, QueuePlace::NotQueued),
        ] {
            let (shared, _recorded) = idle_shared(name);
            let root = if layered { layered_repo(name) } else { repo(name) };
            let key = HoldKey::of(&root, Some("cg-alt"));
            shared.lock().queue.enqueue(JobKind::Open, &key.root, key.folder.as_deref(), &[]).unwrap();
            if running {
                shared.lock().queue.lease_next().unwrap();
            }
            assert_eq!(queue_place_of(&shared, &key.root, None), QueuePlace::NotQueued, "{name}");
            assert_eq!(queue_place_of(&shared, &key.root, key.folder.as_deref()), expected, "{name}");
        }
    }
}
