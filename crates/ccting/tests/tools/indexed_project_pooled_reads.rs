// codechi:test rit
use std::collections::HashSet;
use std::sync::{Arc, Barrier, Condvar, Mutex};
use std::time::{Duration, Instant};

use serde_json::json;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_calls::explore;

#[derive(Default)]
struct ProbeState {
    inside: Vec<usize>,
    max_seen: usize,
    distinct_overlapping: HashSet<usize>,
    gave_up: bool,
}

#[test]
fn rit_indexed_project_pooled_reads_overlap_on_distinct_readers() {
    let repo = IndexedRepo::new(
        "pooled-reads",
        &[
            ("src/a.ts", "export function alphaFlow() { return 1; }\nexport function betaFlow() { return 2; }\n"),
            ("src/b.ts", "export function gammaFlow() { return 3; }\nexport function deltaFlow() { return 4; }\n"),
            ("src/c.ts", "export function epsilonFlow() { return 5; }\nexport function zetaFlow() { return 6; }\n"),
            ("src/d.ts", "export function etaFlow() { return 7; }\nexport function thetaFlow() { return 8; }\n"),
        ],
    );
    let queries = [
        "alphaFlow", "betaFlow", "gammaFlow", "deltaFlow", "epsilonFlow", "zetaFlow",
        "etaFlow", "thetaFlow",
    ];
    let solo: Vec<_> = queries
        .iter()
        .map(|query| explore(&repo, json!({"query": query})))
        .collect();

    let state = Arc::new((Mutex::new(ProbeState::default()), Condvar::new()));
    let probe_state = Arc::clone(&state);
    let probe: Arc<dyn Fn(&::store::Store) + Send + Sync> = Arc::new(move |store| {
        let (lock, changed) = &*probe_state;
        let deadline = Instant::now() + Duration::from_secs(30);
        let pointer = std::ptr::from_ref(store) as usize;
        let mut state = lock.lock().unwrap();
        state.inside.push(pointer);
        state.max_seen = state.max_seen.max(state.inside.len());
        if state.inside.len() >= 2 {
            let distinct: HashSet<_> = state.inside.iter().copied().collect();
            if distinct.len() > state.distinct_overlapping.len() {
                state.distinct_overlapping = distinct;
            }
        }
        changed.notify_all();
        while state.distinct_overlapping.len() < 2 && !state.gave_up {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                state.gave_up = true;
                changed.notify_all();
                break;
            }
            state = changed.wait_timeout(state, remaining).unwrap().0;
        }
        let index = state.inside.iter().position(|&p| p == pointer).unwrap();
        state.inside.remove(index);
    });
    let handle = repo.projects.open(repo.root()).unwrap();
    tool_support::project::with_indexed_project(&*handle, |project| {
        project.set_read_probe(probe.clone());
    })
    .expect("cached project must be an IndexedProject");

    let barrier = Barrier::new(queries.len());
    let concurrent = std::thread::scope(|scope| {
        let workers: Vec<_> = queries
            .iter()
            .map(|query| {
                let repo = &repo;
                let barrier = &barrier;
                scope.spawn(move || {
                    barrier.wait();
                    explore(repo, json!({"query": query}))
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|worker| worker.join().unwrap())
            .collect::<Vec<_>>()
    });

    let state = state.0.lock().unwrap();
    assert!(state.max_seen >= 2, "searches never overlapped");
    assert!(
        state.distinct_overlapping.len() >= 2,
        "overlapping searches did not use distinct Store readers"
    );
    for ((query, actual), expected) in queries.iter().zip(concurrent).zip(solo) {
        assert_eq!(actual, expected, "concurrent answer differs for {query}");
    }
}
