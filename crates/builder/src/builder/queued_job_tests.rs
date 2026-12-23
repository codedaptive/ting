// codechi:test rit
use super::builder_test_support::{default_key, idle_shared};
use super::hold_key::HoldKey;
use super::queued_job::queued_job;
use crate::JobKind;

mod integration {
    use super::*;
    use super::super::builder_test_support::repo;
    use super::super::queue_place_of::queue_place_of;
    use super::super::QueuePlace;
    use crate::registry::{register_project, ProjectKind, RegisterOptions};

    #[test]
    fn zit_queued_job_finds_only_the_keys_seed_or_cold_build() {
        let key = default_key("/r");
        let alt = HoldKey { root: "/r".into(), folder: Some("cg-alt".into()) };

        let rows: [(&str, JobKind, &HoldKey, bool, bool); 8] = [
            ("seed-waiting", JobKind::Seed, &key, false, true),
            ("seed-running", JobKind::Seed, &key, true, true),
            ("cold-build-waiting", JobKind::ColdBuild, &key, false, true),
            ("cold-build-running", JobKind::ColdBuild, &key, true, true),
            ("open-of-the-key", JobKind::Open, &key, false, false),
            ("sync-of-the-key", JobKind::Sync, &key, false, false),
            ("seed-of-another-root", JobKind::Seed, &default_key("/other"), false, false),
            ("seed-in-another-folder", JobKind::Seed, &alt, false, false),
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
    fn zit_only_a_waiting_overlay_open_has_a_layer_build_place() {
        let base = repo("queued-open-base");
        ::store::Store::open_writer(&::store::location::database_path_in(&base, Some("cg-alt"))).unwrap()
            .finish_index_job(&Default::default(), &[], 1).unwrap();
        for (name, overlay, running, expected) in [
            ("overlay", true, false, QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 0 }),
            ("running", true, true, QueuePlace::NotQueued),
            ("ordinary", false, false, QueuePlace::NotQueued),
        ] {
            let (shared, _recorded) = idle_shared(name);
            let root = repo(name);
            if overlay {
                let opts = RegisterOptions {
                    kind: Some(ProjectKind::Overlay),
                    base: Some(base.to_string_lossy().into_owned()),
                    ..Default::default()
                };
                register_project(&shared.options.state_dir, &root, &opts).unwrap();
            }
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
