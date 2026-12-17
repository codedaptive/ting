// codechi:test rit
use super::builder_test_support::{default_key, idle_shared};
use super::hold_key::HoldKey;
use super::queued_job::queued_job;
use crate::JobKind;

mod integration {
    use super::*;

    #[test]
    fn zit_queued_job_finds_only_the_keys_seed_or_cold_build() {
        let key = default_key("/r");
        let alt = HoldKey { root: "/r".into(), folder: Some("cg-alt".into()) };
        // (name, the job's kind, its key, whether it is leased to running, whether `key` finds it)
        let rows: [(&str, JobKind, &HoldKey, bool, bool); 7] = [
            ("seed-waiting", JobKind::Seed, &key, false, true),
            ("seed-running", JobKind::Seed, &key, true, true),
            ("cold-build-waiting", JobKind::ColdBuild, &key, false, true),
            ("cold-build-running", JobKind::ColdBuild, &key, true, true),
            ("sync-of-the-key", JobKind::Sync, &key, false, false),
            ("seed-of-another-root", JobKind::Seed, &default_key("/other"), false, false),
            ("seed-in-another-folder", JobKind::Seed, &alt, false, false),
        ];
        for (name, kind, job_key, running, found) in rows {
            let (shared, _) = idle_shared(&format!("queued-job-{name}"));
            let mut state = shared.lock();
            let id = state.queue.enqueue(kind, &job_key.root, job_key.folder.as_deref(), &[]).unwrap();
            if running {
                assert_eq!(state.queue.lease().map(|job| job.id), Some(id.clone()), "{name}: leased");
            }
            assert_eq!(queued_job(&state, &key), found.then_some(id), "{name}");
        }
    }
}
