// codechi:test zit
use std::sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc};
use store::registry::{BranchNewest, BranchTip, OwnLayerKey, PreparingGraph, Publication, PublishOutcome, Registry, StoreState};
use crate::temp_dir::TempDir;

#[test]
fn publish_reader_view() {
    for kind in ["graph", "generation"] {
        for round in 0..40 {
            let dir = TempDir::new("reader-publication");
            let state = dir.join("state");
            let registry = Registry::open_rebuilding(&state, 100).unwrap();
            let key = OwnLayerKey { folder: "/folder".into(), index_folder: ".ccting".into() };
            let publication = if kind == "graph" {
                registry.prepare_graph(&PreparingGraph { repository: "repo".into(), branch: "main".into(), commit: "commit".into(), parent: None, scope_digest: "scope".into() }).unwrap();
                registry.set_branch_newest(&BranchNewest { repository: "repo".into(), branch: "main".into(), parent: None, scope_digest: "scope".into(), identity: "old".into() }).unwrap();
                registry.set_graph_state(1, StoreState::Publishing, Some("new")).unwrap();
                Publication::Graph { graph_id: 1, branch_tips: vec![BranchTip { branch: "main".into(), commit: "commit".into() }] }
            } else {
                registry.prepare_own_generation(&key, &[]).unwrap();
                registry.set_current_generation(&key, Some(1)).unwrap();
                registry.prepare_own_generation(&key, &["pin".into()]).unwrap();
                registry.set_generation_state(&key, 2, StoreState::Publishing).unwrap();
                Publication::Generation { key: key.clone(), generation: 2, chain: vec!["pin".into()] }
            };
            let stop = Arc::new(AtomicBool::new(false));
            let reader_stop = stop.clone();
            let (ready, started) = mpsc::channel();
            let reader_kind = kind.to_string();
            let thread = std::thread::spawn(move || {
                let reader = Registry::open(&state).unwrap();
                let mut observations = Vec::new();
                loop {
                    let view = reader.read().unwrap();
                    let pair = if reader_kind == "graph" {
                        (view.graphs[0].state.clone(), view.branches[0].identity.clone())
                    } else {
                        (view.own_layers[0].generations[1].state.clone(), format!("{:?}", view.own_layers[0].current_generation))
                    };
                    observations.push(pair);
                    if observations.len() == 1 { ready.send(()).unwrap(); }
                    if reader_stop.load(Ordering::Acquire) { break; }
                    std::thread::yield_now();
                }
                observations
            });
            started.recv().unwrap();
            assert_eq!(registry.publish(&publication).unwrap(), PublishOutcome::Published, "{kind} round {round}");
            stop.store(true, Ordering::Release);
            for (state, pointer) in thread.join().unwrap() {
                let valid = if kind == "graph" {
                    (state == StoreState::Publishing && pointer == "old") || (state == StoreState::Published && pointer == "new")
                } else {
                    (state == StoreState::Publishing && pointer == "Some(1)") || (state == StoreState::Published && pointer == "Some(2)")
                };
                assert!(valid, "{kind} round {round}: {state:?}, {pointer}");
            }
            let after = registry.read().unwrap();
            if kind == "graph" {
                assert_eq!((after.graphs[0].state.clone(), after.branches[0].identity.as_str()), (StoreState::Published, "new"), "{kind} round {round}");
            } else {
                assert_eq!((after.own_layers[0].generations[1].state.clone(), after.own_layers[0].current_generation), (StoreState::Published, Some(2)), "{kind} round {round}");
            }
        }
    }
}

#[test]
fn read_under_write_lock() {
    let dir = TempDir::new("registry-read-under-write-lock");
    let state = dir.join("state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    registry.prepare_graph(&PreparingGraph { repository: "repo".into(), branch: "main".into(), commit: "commit".into(), parent: None, scope_digest: "scope".into() }).unwrap();
    let reader = Registry::open(&state).unwrap();
    let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
    connection.execute_batch("BEGIN IMMEDIATE").unwrap();
    let read = reader.read();
    connection.execute_batch("ROLLBACK").unwrap();
    assert!(read.is_ok(), "read with another connection holding the write lock: {read:?}");
    let read = read.unwrap();
    assert_eq!(read.graphs.len(), 1, "graph visible while write lock held");
    assert_eq!(read.graphs[0].graph_id, 1, "graph visible while write lock held");
    assert_eq!(read.graphs[0].branches, ["main"], "graph visible while write lock held");
}
