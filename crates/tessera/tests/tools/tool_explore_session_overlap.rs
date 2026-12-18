// codechi:test rit
use std::sync::{Arc, Barrier, Condvar, Mutex};
use std::time::{Duration, Instant};

use super::indexed_repo::IndexedRepo;
use super::tool_explore_session_fixture::{engine, explore, session, snapshot, ALPHA, BETA};
use super::tool_explore_session_read::call_count;

#[derive(Default)]
struct ProbeState {
    inside: usize,
    max_seen: usize,
    gave_up: bool,
}

#[test]
fn zit_two_explores_in_one_session_overlap_and_both_record() {
    let repo = IndexedRepo::new(
        "explore-session-overlap",
        &[("src/alpha.ts", ALPHA), ("src/beta.ts", BETA)],
    );
    let root = repo.root();
    let engine = engine();
    let session = session(&engine, root);
    let handle = engine.projects.open(root).unwrap();
    let state = Arc::new((Mutex::new(ProbeState::default()), Condvar::new()));
    let probe_state = Arc::clone(&state);
    let probe = Arc::new(move |_store: &::store::Store| {
        let (lock, changed) = &*probe_state;
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut state = lock.lock().unwrap();
        state.inside += 1;
        state.max_seen = state.max_seen.max(state.inside);
        changed.notify_all();
        while state.max_seen < 2 && !state.gave_up {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                state.gave_up = true;
                changed.notify_all();
                break;
            }
            state = changed.wait_timeout(state, remaining).unwrap().0;
        }
        state.inside -= 1;
    });
    tool_support::project::with_indexed_project(&*handle, |project| {
        project.set_read_probe(probe.clone());
    })
    .expect("cached project must be an IndexedProject");

    let barrier = Barrier::new(2);
    let answers = std::thread::scope(|scope| {
        let workers: Vec<_> = ["alphaFlow", "betaFlow"]
            .into_iter()
            .map(|query| {
                let session = &session;
                let barrier = &barrier;
                scope.spawn(move || {
                    barrier.wait();
                    explore(session, root, query)
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect::<Vec<_>>()
    });

    let state = state.0.lock().unwrap();
    assert!(state.max_seen >= 2, "explores never overlapped: max_seen={}, gave_up={}", state.max_seen, state.gave_up);
    assert!(!state.gave_up, "read probe timed out");
    for (answer, marker) in answers.iter().zip(["alpha-body", "beta-body"]) {
        assert!(!answer.is_error, "{}", answer.text);
        assert!(answer.text.contains(marker), "{}", answer.text);
    }
    assert_eq!(call_count(&snapshot(&session, root), root), 2);
}
