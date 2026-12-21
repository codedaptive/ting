// codechi:test zut
use super::builder_test_support::{default_key, idle_shared};
use super::clear_build_claims::clear_build_claims;
use super::job_start::JobStart;
use crate::JobKind;

#[test]
fn clear_build_claims_preserves_a_handed_start_and_its_building_claim() {
    for (kind, progress, start, building, remaining) in [
        (JobKind::ColdBuild, false, JobStart::AlreadyInitialized, false, None),
        (JobKind::Seed, true, JobStart::Seeded, false, None),
        (JobKind::ColdBuild, false, JobStart::Handed("next".into()), true, Some(JobStart::Handed("next".into()))),
    ] {
        let (shared, _) = idle_shared("clear-build-claims");
        let mut state = shared.lock();
        let key = default_key("/root");
        let id = state.queue.enqueue(kind, &key.root, None, &[]).unwrap();
        let job = state.queue.lease_next().unwrap();
        state.plain_cold_builds.insert(key.clone());
        state.explicit_builds.insert(key.clone());
        state.building.insert(key.clone());
        state.failed_builds.insert(key.clone());
        state.seed_fallbacks.insert(id.clone());
        state.rebuild_jobs.insert(id.clone());
        state.job_starts.insert(id.clone(), start);
        if progress {
            state.progress_requests.insert(id.clone(), vec![1]);
        }

        clear_build_claims(&mut state, &key, &job);

        assert_eq!(state.building.contains(&key), building, "{kind:?} {remaining:?}");
        assert_eq!(state.job_starts.get(&id), remaining.as_ref(), "{kind:?}");
        assert!(!state.plain_cold_builds.contains(&key));
        assert!(!state.explicit_builds.contains(&key));
        assert!(!state.failed_builds.contains(&key));
        assert!(!state.seed_fallbacks.contains(&id));
        assert!(!state.rebuild_jobs.contains(&id));
    }
}
