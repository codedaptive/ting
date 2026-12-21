// codechi:test zit
use super::builder_test_support::{default_key, idle_shared, indexed_repo, repo};
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use ::store::location::database_path;
use ::store::Store;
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
    let runner = Runner { repo: "/repo".into(), lane: Lane::Overlay, root: layer.to_string_lossy().into_owned(), folder: None };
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

#[test]
fn wait_for_bases_blocks_until_build_completion_or_asks_once_for_recovery() {
    for (case, running, phase, expected) in [
        ("finished-running", true, None, None),
        ("unfinished-cold-layer", false, None, Some(JobKind::ColdBuild)),
        ("moving", false, None, Some(JobKind::Open)),
        ("moving-failed", false, Some(HoldPhase::Failed("failed".into())), Some(JobKind::Open)),
        ("moving-held", false, Some(HoldPhase::Held), Some(JobKind::CatchUp)),
    ] {
        let (shared, _recorded) = idle_shared(case);
        let dir = &shared.options.state_dir;
        let cold = expected == Some(JobKind::ColdBuild);
        let base = if cold { repo(case) } else { indexed_repo(case) };
        let layer = repo("layer");
        let key = default_key(base.to_string_lossy());
        register_project(dir, &layer, &RegisterOptions {
            common_dir: Some("/repo".into()),
            base: Some(key.root.clone()),
            kind: Some(ProjectKind::Overlay),
            ..Default::default()
        }).unwrap();
        let runner = Runner { repo: "/repo".into(), lane: Lane::Overlay, root: layer.to_string_lossy().into_owned(), folder: None };
        let mut state = shared.lock();
        if running {
            state.queue.enqueue(JobKind::ColdBuild, &key.root, None, &[]).unwrap();
            state.queue.lease_next().unwrap();
        } else if !cold {
            let store = Store::open_writer(&database_path(&base)).unwrap();
            store.begin_index_job(2).unwrap();
            store.close().unwrap();
            state.base_moving.insert(default_key(layer.to_string_lossy()));
            if let Some(phase) = phase {
                let mut hold = Hold::opening(1);
                hold.phase = phase;
                state.holds.insert(key.clone(), hold);
            }
        }
        let kind = if cold { JobKind::ColdBuild } else { JobKind::Open };
        let id = state.queue.enqueue(kind, layer.to_str().unwrap(), None, &[]).unwrap();
        let pending = state.queue.unclassified();
        state.queue.record_runners(crate::queue::classify_jobs(dir, pending));
        let (mut state, blocked) = wait_for_bases(&shared, state, &runner);
        assert!(state.queue.lease_checked(&runner, &blocked.unwrap()).is_none(), "{case}");
        let jobs = state.queue.state();
        let requests: Vec<_> = jobs.waiting.iter().filter(|job| job.root == key.root).map(|job| job.kind).collect();
        assert_eq!(requests, expected.as_slice(), "{case}");
        let base_runner = Runner { repo: key.root.clone(), lane: Lane::Base, root: key.root.clone(), folder: key.folder.clone() };
        let job = if running {
            jobs.running.first().unwrap().clone()
        } else {
            state.queue.lease(&base_runner).unwrap()
        };
        state.queue.complete(&job.id).unwrap();
        let (mut state, blocked) = wait_for_bases(&shared, state, &runner);
        let leased = state.queue.lease_checked(&runner, &blocked.unwrap());
        assert_eq!(leased.map(|job| job.id), running.then_some(id), "{case}");
        assert!(!state.queue.state().waiting.iter().any(|job| job.root == key.root), "{case}");
    }
}
