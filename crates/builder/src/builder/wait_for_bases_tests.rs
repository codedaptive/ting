// codechi:test zit
use super::builder_test_support::{idle_shared, repo};
use super::queue_layer_builds_at_start::queue_layer_builds_at_start;
use super::wait_for_bases::wait_for_bases;
use crate::registry::{register_project, ProjectKind, RegisterOptions};
use crate::{JobKind, Lane, Runner};

#[test]
fn a_waiting_layer_queues_its_base_once_even_after_the_attempt_ends_without_an_index() {
    let (shared, _recorded) = idle_shared("base-attempt");
    let dir = &shared.options.state_dir;
    let base = repo("unbuilt");
    let layer = repo("waiting");
    let opts = RegisterOptions {
        common_dir: Some("/repo".into()),
        base: Some(base.to_string_lossy().into_owned()),
        kind: Some(ProjectKind::Overlay),
        ..Default::default()
    };
    register_project(dir, &layer, &opts).unwrap();
    queue_layer_builds_at_start(&shared);
    let runner = Runner { repo: "/repo".into(), lane: Lane::Overlay };
    let mut state = shared.lock();
    let pending = state.queue.unclassified();
    state.queue.record_runners(crate::queue::classify_jobs(dir, pending));
    let (mut state, blocked) = wait_for_bases(&shared, state, &runner);
    assert!(state.queue.lease_checked(&runner, &blocked.unwrap()).is_none());
    let build = state.queue.lease_next().unwrap();
    assert_eq!(build.kind, JobKind::ColdBuild);
    assert_eq!(build.root, base.to_string_lossy());
    state.queue.complete(&build.id).unwrap();
    let (mut state, blocked) = wait_for_bases(&shared, state, &runner);
    assert!(state.queue.lease_checked(&runner, &blocked.unwrap()).is_none());
    let waiting = state.queue.state().waiting;
    assert_eq!(waiting.len(), 1);
    assert_eq!(waiting[0].root, layer.to_string_lossy());
    assert_eq!(waiting[0].kind, JobKind::Open);
}
