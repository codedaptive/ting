// codechi:test zit
use store::registry::{
    lineage_read, BranchNewest, JobTarget, LeaseHolder, LineageGraph, LineageNewest, LineageStep, OwnLayerKey, PreparingGraph, Registry,
    RetireOutcome, StoreRef, StoreState, ViewOutcome,
};
use store::StoreError;

use crate::temp_dir::TempDir;

fn graph(branch: &str) -> PreparingGraph {
    PreparingGraph { repository: "repo".into(), branch: branch.into(), commit: "commit".into(), parent: None, scope_digest: "scope".into() }
}

fn key(folder: &str) -> OwnLayerKey {
    OwnLayerKey { folder: folder.into(), index_folder: ".ccting".into() }
}

fn target() -> JobTarget {
    JobTarget::Branch { repository: "repo".into(), branch: "main".into(), commit: "commit".into() }
}

#[test]
fn open() {
    let dir = TempDir::new("registry-open");
    let state = dir.join("new/state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    registry.prepare_graph(&graph("main")).unwrap();
    drop(registry);
    assert!(state.join("ccting-graphs.db").is_file());
    assert_eq!(Registry::open(&state).unwrap().read().unwrap().graphs[0].branches, ["main"]);
    let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
    assert_eq!(connection.execute("UPDATE _storagekit_migrations SET version = 1 WHERE kit_id = 'tessera.registry'", []).unwrap(), 1);
    drop(connection);
    assert!(matches!(Registry::open(&state), Err(StoreError::SchemaVersion { found: 1, expected: 2 })));
}

#[test]
fn read() {
    let dir = TempDir::new("registry-read");
    let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
    registry.prepare_graph(&graph("z")).unwrap();
    registry.prepare_graph(&graph("a")).unwrap();
    registry.add_graph_branch(1, "a").unwrap();
    for (repository, branch, parent, scope) in [("z", "a", None, "a"), ("a", "z", Some("x"), "a"), ("a", "z", None, "b"), ("a", "z", None, "a")] {
        registry.set_branch_newest(&BranchNewest { repository: repository.into(), branch: branch.into(), parent: parent.map(String::from), scope_digest: scope.into(), identity: "id".into() }).unwrap();
    }
    registry.prepare_own_generation(&key("/z"), &["near".into(), "far".into()]).unwrap();
    registry.prepare_own_generation(&key("/a"), &[]).unwrap();
    registry.prepare_own_generation(&key("/z"), &[]).unwrap();
    registry.queue_job(&target(), &["z".into(), "a".into()]).unwrap();
    registry.queue_job(&JobTarget::Folder { key: key("/a"), chain: vec!["near".into(), "far".into()] }, &[]).unwrap();
    let read = registry.read().unwrap();
    assert_eq!(read.graphs.iter().map(|g| g.graph_id).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(read.graphs[0].branches, ["a", "z"]);
    assert_eq!(read.branches.iter().map(|b| (b.repository.as_str(), b.branch.as_str(), b.parent.as_deref(), b.scope_digest.as_str())).collect::<Vec<_>>(), [("a", "z", None, "a"), ("a", "z", None, "b"), ("a", "z", Some("x"), "a"), ("z", "a", None, "a")]);
    assert_eq!(read.own_layers.iter().map(|o| o.key.folder.as_str()).collect::<Vec<_>>(), ["/a", "/z"]);
    assert_eq!(read.own_layers[1].generations.iter().map(|g| g.generation).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(read.own_layers[1].generations[0].pins, ["near", "far"]);
    assert_eq!(read.jobs.iter().map(|j| j.job_id).collect::<Vec<_>>(), [1, 2]);
    assert_eq!(read.jobs[0].needs, ["a", "z"]);
    assert_eq!(read.jobs[1].target, JobTarget::Folder { key: key("/a"), chain: vec!["near".into(), "far".into()] });
}

#[test]
fn read_only_state() {
    for case in ["write-free", "missing", "newer format", "busy"] {
        let dir = TempDir::new("registry-read-only");
        let state = dir.join("state");
        let path = state.join("ccting-graphs.db");
        match case {
            "write-free" => {
                let writer = Registry::open_rebuilding(&state, 100).unwrap();
                writer.prepare_graph(&graph("main")).unwrap();
                writer.set_graph_state(1, StoreState::Published, Some("id")).unwrap();
                writer.set_branch_newest(&BranchNewest {
                    repository: "repo".into(), branch: "main".into(), parent: None,
                    scope_digest: "scope".into(), identity: "id".into(),
                }).unwrap();
                writer.prepare_graph(&graph("main")).unwrap();
                let expected_state = writer.read().unwrap();
                let files = ["ccting-graphs.db", "ccting-graphs.db-wal", "ccting-graphs.db-shm"];
                let snapshot = || files.map(|name| {
                    let file = state.join(name);
                    std::fs::metadata(&file).ok().map(|metadata| {
                        (std::fs::read(&file).unwrap(), metadata.modified().unwrap())
                    })
                });
                let before = snapshot();
                assert!(before.iter().all(Option::is_some), "{case}: expected database, WAL and SHM");
                let read = Registry::read_only_state(&state).unwrap().unwrap();
                assert_eq!(read, expected_state, "{case}: registry state");
                assert_eq!(lineage_read(&read, None, &[LineageStep {
                    repository: "repo".into(), branch: "main".into(), parent: None, scope_digest: "scope".into(),
                }]), vec![LineageNewest {
                    newest: Some(LineageGraph { graph_id: 1, commit: "commit".into(), state: StoreState::Published }),
                    in_progress: Some(LineageGraph { graph_id: 2, commit: "commit".into(), state: StoreState::Preparing }),
                    pinned: None,
                }], "{case}: lineage");
                assert_eq!(snapshot(), before, "{case}: database files changed");
                drop(writer);
            }
            "missing" => {
                assert_eq!(Registry::read_only_state(&state).unwrap(), None, "{case}");
                assert!(!path.exists(), "{case}: database created");
            }
            "newer format" => {
                drop(Registry::open_rebuilding(&state, 100).unwrap());
                let connection = rusqlite::Connection::open(&path).unwrap();
                assert_eq!(connection.execute("UPDATE _storagekit_migrations SET version = 3 WHERE kit_id = 'tessera.registry'", []).unwrap(), 1, "{case}");
                drop(connection);
                let before = std::fs::read(&path).unwrap();
                assert_eq!(Registry::read_only_state(&state).unwrap(), None, "{case}");
                assert_eq!(std::fs::read(&path).unwrap(), before, "{case}: database changed");
            }
            "busy" => {
                drop(Registry::open_rebuilding(&state, 100).unwrap());
                let connection = rusqlite::Connection::open(&path).unwrap();
                connection.execute_batch("PRAGMA journal_mode=DELETE; BEGIN EXCLUSIVE").unwrap();
                let before = std::fs::read(&path).unwrap();
                assert_eq!(Registry::read_only_state(&state).unwrap(), None, "{case}");
                assert_eq!(std::fs::read(&path).unwrap(), before, "{case}: database changed");
                drop(connection);
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn status_state() {
    for case in ["state", "missing", "newer format", "busy"] {
        let dir = TempDir::new("registry-status-state");
        let state = dir.join("state");
        let path = state.join("ccting-graphs.db");
        match case {
            "state" => {
                let writer = Registry::open_rebuilding(&state, 100).unwrap();
                writer.prepare_graph(&graph("main")).unwrap();
                writer.set_graph_state(1, StoreState::Published, Some("id")).unwrap();
                writer.set_branch_newest(&BranchNewest {
                    repository: "repo".into(), branch: "main".into(), parent: None,
                    scope_digest: "scope".into(), identity: "id".into(),
                }).unwrap();
                writer.prepare_graph(&graph("main")).unwrap();
                let expected = writer.read().unwrap();
                assert_eq!(Registry::status_state(&state).unwrap(), expected, "{case}");
            }
            "missing" => {
                assert!(matches!(Registry::status_state(&state), Err(StoreError::NoIndex { path: missing }) if missing == path), "{case}");
                assert!(!path.exists(), "{case}: database created");
                assert!(!state.exists(), "{case}: state directory created");
            }
            "newer format" => {
                drop(Registry::open_rebuilding(&state, 100).unwrap());
                let connection = rusqlite::Connection::open(&path).unwrap();
                assert_eq!(connection.execute("UPDATE _storagekit_migrations SET version = 3 WHERE kit_id = 'tessera.registry'", []).unwrap(), 1, "{case}");
                drop(connection);
                let before = std::fs::read(&path).unwrap();
                assert!(matches!(Registry::status_state(&state), Err(StoreError::SchemaVersion { found: 3, expected: 2 })), "{case}");
                assert_eq!(std::fs::read(&path).unwrap(), before, "{case}: database changed");
            }
            "busy" => {
                drop(Registry::open_rebuilding(&state, 100).unwrap());
                let connection = rusqlite::Connection::open(&path).unwrap();
                connection.execute_batch("PRAGMA journal_mode=DELETE; BEGIN EXCLUSIVE").unwrap();
                let before = std::fs::read(&path).unwrap();
                let error = Registry::status_state(&state).err().unwrap();
                assert!(error.is_busy(), "{case}: {error:?}");
                assert_eq!(std::fs::read(&path).unwrap(), before, "{case}: database changed");
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn prepare_graph() {
    let dir = TempDir::new("registry-prepare-graph");
    let state = dir.join("state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    for (branch, id, name) in [("main", 1, "1.db"), ("next", 2, "2.db")] {
        let (actual, path) = registry.prepare_graph(&graph(branch)).unwrap();
        assert_eq!((actual, path), (id, state.join("graphs/preparing").join(name)));
    }
    let read = registry.read().unwrap();
    assert_eq!(read.graphs[0].state, StoreState::Preparing);
    assert_eq!(read.graphs[0].identity, None);
    assert_eq!(read.graphs[0].branches, ["main"]);
    assert_eq!(read.graphs[0].file, state.join("graphs/preparing/1.db"));
}

#[test]
fn add_graph_branch() {
    let dir = TempDir::new("registry-branch");
    let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
    registry.prepare_graph(&graph("main")).unwrap();
    for branch in ["other", "other"] { registry.add_graph_branch(1, branch).unwrap(); }
    let before = registry.read().unwrap();
    assert_eq!(before.graphs[0].branches, ["main", "other"]);
    assert!(matches!(registry.add_graph_branch(7, "x"), Err(StoreError::NotInRegistry { what }) if what == "graph 7"));
    assert_eq!(registry.read().unwrap(), before);
}

#[test]
fn set_graph_state() {
    let dir = TempDir::new("registry-graph-state");
    let state = dir.join("state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    registry.prepare_graph(&graph("main")).unwrap();
    for (value, identity) in [(StoreState::Publishing, Some("abc")), (StoreState::Published, None)] {
        registry.set_graph_state(1, value.clone(), identity).unwrap();
        let graph = &registry.read().unwrap().graphs[0];
        assert_eq!(graph.state, value);
        assert_eq!(graph.identity.as_deref(), Some("abc"));
        assert_eq!(graph.file, state.join("graphs/abc.db"));
    }
    let before = registry.read().unwrap();
    assert!(matches!(registry.set_graph_state(1, StoreState::Retiring, Some("different")), Err(StoreError::IncompatibleStore { path, expected, found: Some(found) }) if path == state.join("ccting-graphs.db") && expected == "abc" && found == "different"));
    assert!(matches!(registry.set_graph_state(7, StoreState::Retiring, None), Err(StoreError::NotInRegistry { what }) if what == "graph 7"));
    assert_eq!(registry.read().unwrap(), before);

    let job = registry.queue_job(&target(), &[]).unwrap();
    registry.hold_graph(job, 1).unwrap();
    let before = registry.read().unwrap();
    assert!(matches!(registry.set_graph_state(1, StoreState::Retiring, None), Err(StoreError::HeldByJob { graph_id: 1, job_id }) if job_id == job));
    assert_eq!(registry.read().unwrap(), before);
    registry.set_graph_state(1, StoreState::Publishing, None).unwrap();
    assert_eq!(registry.read().unwrap().graphs[0].state, StoreState::Publishing);
    registry.end_job(job).unwrap();
    registry.set_graph_state(1, StoreState::Retiring, None).unwrap();
    assert_eq!(registry.read().unwrap().graphs[0].state, StoreState::Retiring);
}

#[test]
fn set_branch_newest() {
    let dir = TempDir::new("registry-newest");
    let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
    for (parent, identity) in [(None, "one"), (Some("x"), "two"), (None, "three")] {
        registry.set_branch_newest(&BranchNewest { repository: "repo".into(), branch: "main".into(), parent: parent.map(String::from), scope_digest: "scope".into(), identity: identity.into() }).unwrap();
    }
    let branches = registry.read().unwrap().branches;
    assert_eq!(branches.len(), 2);
    assert_eq!((branches[0].parent.as_deref(), branches[0].identity.as_str()), (None, "three"));
    assert_eq!((branches[1].parent.as_deref(), branches[1].identity.as_str()), (Some("x"), "two"));
}

#[test]
fn own_layer_folder_compares_match_the_win32_namespace_spelling() {
    for case in ["prepare", "remove", "discard"] {
        let dir = TempDir::new(case);
        let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
        let prefixed = OwnLayerKey { folder: r"\\?\C:\repo".into(), index_folder: "index".into() };
        let standard = OwnLayerKey { folder: r"C:\repo".into(), index_folder: "index".into() };
        assert_eq!(registry.prepare_own_generation(&prefixed, &[]).unwrap(), 1, "{case}");
        match case {
            "prepare" => {
                assert_eq!(registry.prepare_own_generation(&standard, &[]).unwrap(), 2, "{case}");
                assert_eq!(registry.read().unwrap().own_layers.len(), 1, "{case}");
            }
            "remove" => {
                let file = std::path::Path::new(r"\\?\C:\repo").join("index").join("ccting-own-1.db");
                assert_eq!(registry.remove_own_layer(&standard).unwrap(), Ok(vec![file]), "{case}");
                assert!(registry.read().unwrap().own_layers.is_empty(), "{case}");
            }
            "discard" => {
                let store = store::registry::RegistryStore::Generation { key: standard, generation: 1 };
                registry.discard_store(&store).unwrap();
                assert!(registry.read().unwrap().own_layers[0].generations.is_empty(), "{case}");
            }
            _ => unreachable!(),
        }
    }
}

#[test]
fn prepare_own_generation() {
    let dir = TempDir::new("registry-generation");
    let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
    for (folder, expected) in [("/a", 1), ("/b", 1), ("/a", 2)] {
        assert_eq!(registry.prepare_own_generation(&key(folder), &["near".into(), "far".into()]).unwrap(), expected);
    }
    let layers = registry.read().unwrap().own_layers;
    assert_eq!(layers[0].current_generation, None);
    assert_eq!(layers[0].generations[0].file, std::path::PathBuf::from("/a/.ccting/ccting-own-1.db"));
    assert_eq!(layers[0].generations[1].file, std::path::PathBuf::from("/a/.ccting/ccting-own-2.db"));
    assert_eq!(layers[0].generations[0].state, StoreState::Preparing);
    assert_eq!(layers[0].generations[0].pins, ["near", "far"]);
}

#[test]
fn remove_own_layer() {
    let dir = TempDir::new("registry-remove-own-layer");
    let state = dir.join("state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    registry.prepare_graph(&graph("main")).unwrap();
    registry.add_graph_branch(1, "other").unwrap();
    registry.set_branch_newest(&BranchNewest {
        repository: "repo".into(), branch: "main".into(), parent: None,
        scope_digest: "scope".into(), identity: "id".into(),
    }).unwrap();
    registry.prepare_own_generation(&key("/a"), &["near".into(), "far".into()]).unwrap();
    registry.prepare_own_generation(&key("/a"), &["near".into(), "far".into()]).unwrap();
    registry.prepare_own_generation(&key("/b"), &["near".into()]).unwrap();
    let before = registry.read().unwrap();
    let graph_file = &before.graphs[0].file;
    std::fs::create_dir_all(graph_file.parent().unwrap()).unwrap();
    std::fs::write(graph_file, b"graph contents").unwrap();
    assert_eq!(
        registry.remove_own_layer(&key("/a")).unwrap(),
        Ok(vec![std::path::PathBuf::from("/a/.ccting/ccting-own-1.db"), std::path::PathBuf::from("/a/.ccting/ccting-own-2.db")]),
    );
    let after = registry.read().unwrap();
    assert_eq!(after.graphs, before.graphs);
    assert_eq!(after.branches, before.branches);
    assert_eq!(after.own_layers.len(), 1);
    assert_eq!(after.own_layers[0].key, key("/b"));
    assert_eq!(after.own_layers[0].generations.len(), 1);
    assert_eq!(after.own_layers[0].generations[0].pins, ["near"]);
    assert_eq!(std::fs::read(graph_file).unwrap(), b"graph contents");
    assert_eq!(registry.remove_own_layer(&key("/zzz")).unwrap(), Ok(vec![]));
    assert_eq!(registry.read().unwrap(), after);
    registry.prepare_own_generation(&key("/a"), &["fresh".into()]).unwrap();
    let renewed = registry.read().unwrap();
    assert_eq!(renewed.own_layers[0].generations[0].pins, ["fresh"]);

    let local_folder = dir.join("own");
    let local_key = key(local_folder.to_str().unwrap());
    let local_index = local_folder.join(".ccting");
    std::fs::create_dir_all(&local_index).unwrap();
    let generation_file = local_index.join("ccting-own-1.db");
    std::fs::write(&generation_file, b"generation contents").unwrap();
    registry.prepare_own_generation(&local_key, &[]).unwrap();
    assert_eq!(registry.remove_own_layer(&local_key).unwrap(), Ok(vec![generation_file.clone()]));
    assert_eq!(std::fs::read(generation_file).unwrap(), b"generation contents");
}

#[test]
fn remove_own_layer_protection() {
    for (case, lease, folder_job, branch_job, expected) in [
        ("lease", true, false, false, Some(RetireOutcome::Leased)),
        ("folder job", false, true, false, Some(RetireOutcome::NeededByJob)),
        ("branch job", false, false, true, None),
        ("lease and folder job", true, true, false, Some(RetireOutcome::Leased)),
    ] {
        let dir = TempDir::new(case);
        let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
        let key = key("/a");
        let holder = LeaseHolder { pid: 12, started_at: 34 };
        registry.prepare_own_generation(&key, &[]).unwrap();
        registry.set_generation_state(&key, 1, StoreState::Published).unwrap();
        registry.set_current_generation(&key, Some(1)).unwrap();
        let view = if lease {
            match registry.take_view(&key, &holder).unwrap() {
                ViewOutcome::Taken(view) => Some(view.view_id),
                other => panic!("{case}: {other:?}"),
            }
        } else {
            None
        };
        registry.prepare_own_generation(&key, &[]).unwrap();
        registry.set_generation_state(&key, 2, StoreState::Published).unwrap();
        registry.set_current_generation(&key, Some(2)).unwrap();
        let job = if folder_job {
            Some(registry.queue_job(&JobTarget::Folder { key: key.clone(), chain: vec![] }, &[]).unwrap())
        } else if branch_job {
            Some(registry.queue_job(&target(), &[]).unwrap())
        } else {
            None
        };
        if let Some(expected) = expected {
            let before = registry.read().unwrap();
            assert_eq!(registry.remove_own_layer(&key).unwrap(), Err(expected), "{case}");
            assert_eq!(registry.read().unwrap(), before, "{case}");
        }
        if let Some(view_id) = view {
            registry.end_view(&holder, view_id).unwrap();
            if folder_job {
                let before = registry.read().unwrap();
                assert_eq!(registry.remove_own_layer(&key).unwrap(), Err(RetireOutcome::NeededByJob), "{case}");
                assert_eq!(registry.read().unwrap(), before, "{case}");
            }
        }
        if folder_job {
            registry.end_job(job.unwrap()).unwrap();
        }
        assert_eq!(registry.remove_own_layer(&key).unwrap(), Ok(vec![
            std::path::PathBuf::from("/a/.ccting/ccting-own-1.db"),
            std::path::PathBuf::from("/a/.ccting/ccting-own-2.db"),
        ]), "{case}");
    }
}

#[test]
fn set_generation_state() {
    let dir = TempDir::new("registry-generation-state");
    let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
    registry.prepare_own_generation(&key("/a"), &[]).unwrap();
    for state in [StoreState::Publishing, StoreState::Published, StoreState::Retiring] {
        registry.set_generation_state(&key("/a"), 1, state.clone()).unwrap();
        assert_eq!(registry.read().unwrap().own_layers[0].generations[0].state, state);
    }
    let before = registry.read().unwrap();
    assert!(matches!(registry.set_generation_state(&key("/missing"), 1, StoreState::Published), Err(StoreError::NotInRegistry { what }) if what == "own layer /missing/.ccting"));
    assert!(matches!(registry.set_generation_state(&key("/a"), 3, StoreState::Published), Err(StoreError::NotInRegistry { what }) if what == "generation /a/.ccting#3"));
    assert_eq!(registry.read().unwrap(), before);
}

#[test]
fn set_current_generation() {
    let dir = TempDir::new("registry-current");
    let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
    registry.prepare_own_generation(&key("/a"), &[]).unwrap();
    for value in [Some(1), None] {
        registry.set_current_generation(&key("/a"), value).unwrap();
        assert_eq!(registry.read().unwrap().own_layers[0].current_generation, value);
    }
    let before = registry.read().unwrap();
    assert!(matches!(registry.set_current_generation(&key("/missing"), None), Err(StoreError::NotInRegistry { what }) if what == "own layer /missing/.ccting"));
    assert!(matches!(registry.set_current_generation(&key("/a"), Some(3)), Err(StoreError::NotInRegistry { what }) if what == "generation /a/.ccting#3"));
    assert_eq!(registry.read().unwrap(), before);
}

#[test]
fn queue_job() {
    let dir = TempDir::new("registry-queue");
    let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
    assert_eq!(registry.queue_job(&target(), &["b".into(), "a".into()]).unwrap(), 1);
    registry.end_job(1).unwrap();
    assert_eq!(registry.queue_job(&target(), &[]).unwrap(), 2);
    assert_eq!(registry.read().unwrap().jobs[0].job_id, 2);
}

#[test]
fn hold_graph() {
    for (case, job, graph_id, error) in [
        ("hold", 1, 1, None),
        ("unknown job", 7, 1, Some("job 7")),
        ("unknown graph", 1, 7, Some("graph 7")),
        ("reopen old registry", 1, 1, None),
    ] {
        let dir = TempDir::new(case);
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        registry.prepare_graph(&graph("main")).unwrap();
        registry.queue_job(&target(), &[]).unwrap();
        if case == "reopen old registry" {
            drop(registry);
            let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
            connection.execute("DROP TABLE registry_job_graphs", []).unwrap();
            drop(connection);
            let registry = Registry::open(&state).unwrap();
            assert_eq!(registry.read().unwrap().graphs[0].branches, ["main"], "{case}");
            registry.hold_graph(job, graph_id).unwrap();
            let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
            let count: i64 = connection.query_row("SELECT COUNT(*) FROM registry_job_graphs WHERE job_id = 1 AND graph_id = 1", [], |row| row.get(0)).unwrap();
            assert_eq!(count, 1, "{case}");
            continue;
        }
        let before = registry.read().unwrap();
        let result = registry.hold_graph(job, graph_id);
        if let Some(expected) = error {
            assert!(matches!(result, Err(StoreError::NotInRegistry { what }) if what == expected), "{case}");
            assert_eq!(registry.read().unwrap(), before, "{case}");
        } else {
            result.unwrap();
            registry.hold_graph(job, graph_id).unwrap();
        }
        let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
        let rows: Vec<(i64, i64)> = connection.prepare("SELECT job_id, graph_id FROM registry_job_graphs").unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?))).unwrap().map(Result::unwrap).collect();
        assert_eq!(rows, if error.is_some() { vec![] } else { vec![(1, 1)] }, "{case}");
    }
}

#[test]
fn end_job() {
    let dir = TempDir::new("registry-end");
    let state = dir.join("state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    registry.queue_job(&target(), &["needed".into()]).unwrap();
    let graph_id = registry.prepare_graph(&graph("main")).unwrap().0;
    registry.hold_graph(1, graph_id).unwrap();
    let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
    let count = || connection.query_row("SELECT COUNT(*) FROM registry_job_needs WHERE job_id = 1", [], |row| row.get::<_, i64>(0)).unwrap();
    let graph_count = || connection.query_row("SELECT COUNT(*) FROM registry_job_graphs WHERE job_id = 1", [], |row| row.get::<_, i64>(0)).unwrap();
    assert_eq!(count(), 1);
    assert_eq!(graph_count(), 1);
    registry.end_job(1).unwrap();
    assert_eq!(count(), 0);
    assert_eq!(graph_count(), 0);
    let before = registry.read().unwrap();
    assert!(before.jobs.is_empty());
    assert!(matches!(registry.end_job(4), Err(StoreError::NotInRegistry { what }) if what == "job 4"));
    assert_eq!(registry.read().unwrap(), before);
}

#[test]
fn record_use() {
    let dir = TempDir::new("registry-use");
    let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
    registry.prepare_graph(&graph("main")).unwrap();
    registry.prepare_own_generation(&key("/a"), &[]).unwrap();
    for (store, at) in [(StoreRef::Graph(1), 12), (StoreRef::OwnLayer(key("/a")), 23)] { registry.record_use(&store, at).unwrap(); }
    let before = registry.read().unwrap();
    assert_eq!(before.graphs[0].last_used_at, Some(12));
    assert_eq!(before.own_layers[0].last_used_at, Some(23));
    for (store, expected) in [(StoreRef::Graph(7), "graph 7"), (StoreRef::OwnLayer(key("/missing")), "own layer /missing/.ccting")] {
        assert!(matches!(registry.record_use(&store, 55), Err(StoreError::NotInRegistry { what }) if what == expected));
    }
    assert_eq!(registry.read().unwrap(), before);
}

#[test]
fn record_unreferenced() {
    let dir = TempDir::new("registry-unreferenced");
    let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
    registry.prepare_graph(&graph("main")).unwrap();
    registry.prepare_own_generation(&key("/a"), &[]).unwrap();
    for value in [Some(33), None] {
        for store in [StoreRef::Graph(1), StoreRef::OwnLayer(key("/a"))] { registry.record_unreferenced(&store, value).unwrap(); }
        let read = registry.read().unwrap();
        assert_eq!(read.graphs[0].unreferenced_since, value);
        assert_eq!(read.own_layers[0].unreferenced_since, value);
    }
    let before = registry.read().unwrap();
    for (store, expected) in [(StoreRef::Graph(7), "graph 7"), (StoreRef::OwnLayer(key("/missing")), "own layer /missing/.ccting")] {
        assert!(matches!(registry.record_unreferenced(&store, Some(55)), Err(StoreError::NotInRegistry { what }) if what == expected));
    }
    assert_eq!(registry.read().unwrap(), before);
}
