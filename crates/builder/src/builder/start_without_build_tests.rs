// codechi:test zit
use super::cold_start::ColdStart;
use super::job_start::JobStart;
use super::start_without_build::start_without_build;
use crate::builder::builder_test_support::{default_key, idle_shared, repo};
use crate::builder::queue_place_of::queue_place_of;
use crate::builder::QueuePlace;
use crate::JobKind;

#[test]
fn zit_failed_start_seed_hands_its_place_to_a_first_cold_build() {
    let (shared, _) = idle_shared("seed-fallback-place");
    let target = repo("seed-fallback-target").canonicalize().unwrap();
    let key = default_key(target.to_string_lossy());
    let id = {
        let mut state = shared.lock();
        let id = state.queue.enqueue(JobKind::ColdBuild, &key.root, None, &[]).unwrap();
        state.queue.lease_next().unwrap();
        id
    };
    let decision = ColdStart::Seed(target.join("missing-source"));
    let start = start_without_build(&shared, &id, &key, false, false, decision).unwrap();
    assert!(matches!(start, Some(JobStart::Handed(_))));
    shared.lock().queue.complete(&id).unwrap();
    assert_eq!(queue_place_of(&shared, &key.root, None), QueuePlace::Queued { jobs_ahead: 0, cold_builds_ahead: 0 });
}
