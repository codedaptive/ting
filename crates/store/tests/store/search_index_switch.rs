// codechi:test zit
use std::path::{Path, PathBuf};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}, mpsc};
use store::identity::{GraphIdentityFields, IdentityRecord};
use store::location::search_generation_path;
use store::registry::{GraphRecord, PreparingGraph, RecoveryFinding, Registry, RegistryStore, StoreState};
use store::{Store, StoreBatch, StoreError};
use crate::temp_dir::TempDir;

fn prepare(registry: &Registry) {
    registry.prepare_graph(&PreparingGraph { repository: "repo".into(), branch: "main".into(), commit: "commit".into(), parent: None, scope_digest: "scope".into() }).unwrap();
}

fn fixture(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    rusqlite::Connection::open(path).unwrap().execute("CREATE TABLE fixture (value INTEGER)", []).unwrap();
}

fn view(graph: &GraphRecord) -> (PathBuf, i64, Vec<PathBuf>) {
    (graph.search_index_file.clone(), graph.search_generation, graph.superseded_search_index_files.clone())
}

#[test]
fn switch_search_index_reader_view() {
    for (case, has_zero, prior_switch) in [("missing", false, false), ("stale", true, false), ("stale switched", true, true)] {
        for round in 0..20 {
            let dir = TempDir::new("switch-reader");
            let state = dir.join("state");
            let registry = Registry::open_rebuilding(&state, 100).unwrap();
            prepare(&registry);
            registry.set_graph_state(1, StoreState::Published, Some("identity")).unwrap();
            let graph = state.join("graphs/identity.db");
            let zero = state.join("graphs/identity.search.db");
            let one = state.join("graphs/identity.search-1.db");
            let two = state.join("graphs/identity.search-2.db");
            for (n, expected) in [(0, &zero), (1, &one), (2, &two)] {
                assert_eq!(search_generation_path(&graph, n), *expected, "{case} round {round}: generation {n}");
            }
            fixture(&graph);
            if has_zero { fixture(&zero); }
            if prior_switch {
                fixture(&one);
                assert_eq!(registry.switch_search_index(1, &one).unwrap(), 1, "{case} round {round}: first switch");
            }
            let next = if prior_switch { &two } else { &one };
            fixture(next);
            let old = if prior_switch { (one.clone(), 1, vec![zero.clone()]) } else { (zero.clone(), 0, vec![]) };
            let new = if prior_switch { (two.clone(), 2, vec![zero.clone(), one.clone()]) } else { (one.clone(), 1, vec![zero.clone()]) };
            assert_eq!(view(&registry.read().unwrap().graphs[0]), old, "{case} round {round}: initial view");
            let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
            let row = || {
                let mut statement = connection.prepare("SELECT * FROM registry_graphs WHERE graph_id = 1").unwrap();
                let columns = statement.column_count();
                statement.query_row([], |row| (0..columns).map(|i| row.get::<_, rusqlite::types::Value>(i)).collect::<rusqlite::Result<Vec<_>>>()).unwrap()
            };
            let before_row = row();
            let graph_bytes = std::fs::read(&graph).unwrap();
            let stop = Arc::new(AtomicBool::new(false));
            let reader_stop = stop.clone();
            let (ready, started) = mpsc::channel();
            let reader_state = state.clone();
            let thread = std::thread::spawn(move || {
                let reader = Registry::open(&reader_state).unwrap();
                let mut observations = Vec::new();
                loop {
                    observations.push(view(&reader.read().unwrap().graphs[0]));
                    if observations.len() == 1 { ready.send(()).unwrap(); }
                    if reader_stop.load(Ordering::Acquire) { break; }
                    std::thread::yield_now();
                }
                observations
            });
            started.recv().unwrap();
            assert_eq!(registry.switch_search_index(1, next).unwrap(), new.1, "{case} round {round}: generation");
            stop.store(true, Ordering::Release);
            for observation in thread.join().unwrap() {
                assert!(observation == old || observation == new, "{case} round {round}: mixed view {observation:?}");
            }
            assert_eq!(view(&registry.read().unwrap().graphs[0]), new, "{case} round {round}: final view");
            assert_eq!(row(), before_row, "{case} round {round}: graph registry row unchanged");
            assert_eq!(std::fs::read(&graph).unwrap(), graph_bytes, "{case} round {round}: graph file unchanged");
        }
    }
}

#[test]
fn switch_search_index_refused() {
    for (case, state_kind, id) in [
        ("preparing", StoreState::Preparing, 1), ("publishing", StoreState::Publishing, 1),
        ("retiring", StoreState::Retiring, 1), ("unknown", StoreState::Published, 7),
        ("wrong name", StoreState::Published, 1), ("missing file", StoreState::Published, 1),
    ] {
        let dir = TempDir::new("switch-refused");
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        prepare(&registry);
        registry.set_graph_state(1, state_kind, Some("identity")).unwrap();
        let file = state.join(if case == "wrong name" { "graphs/identity.search-2.db" } else { "graphs/identity.search-1.db" });
        if case != "missing file" { fixture(&file); }
        let before = registry.read().unwrap();
        let result = registry.switch_search_index(id, &file);
        match case {
            "wrong name" => assert!(matches!(result, Err(StoreError::Unreadable { path, .. }) if path == file), "{case}") ,
            "missing file" => assert!(matches!(result, Err(StoreError::NoIndex { path }) if path == file), "{case}"),
            _ => assert!(matches!(result, Err(StoreError::NotInRegistry { what }) if what == format!("published graph {id}")), "{case}"),
        }
        assert_eq!(registry.read().unwrap(), before, "{case}: registry unchanged");
    }
}

#[test]
fn discard_after_switch() {
    let dir = TempDir::new("discard-switched");
    let state = dir.join("state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    prepare(&registry);
    registry.set_graph_state(1, StoreState::Published, Some("identity")).unwrap();
    let files = ["identity.db", "identity.search.db", "identity.search-delta.db", "identity.search-1.db", "identity.search-1-delta.db", "identity.search-2.db", "identity.search-2-delta.db"].map(|name| state.join("graphs").join(name));
    for file in &files { fixture(file); }
    assert_eq!(registry.switch_search_index(1, &files[3]).unwrap(), 1, "discard: first switch");
    assert_eq!(registry.switch_search_index(1, &files[5]).unwrap(), 2, "discard: second switch");
    let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
    let count = || connection.query_row("SELECT COUNT(*) FROM registry_graph_search_files WHERE graph_id = 1", [], |row| row.get::<_, i64>(0)).unwrap();
    assert!(count() > 0, "discard: search rows exist before removal");
    registry.discard_store(&RegistryStore::Graph(1)).unwrap();
    for file in &files { assert!(!file.exists(), "discard: {} remains", file.display()); }
    assert_eq!(count(), 0, "discard: search rows removed");
    assert!(registry.read().unwrap().graphs.is_empty(), "discard: graph removed");
}

#[test]
fn recovery_names_switched_files() {
    for (case, graph_present) in [("graph present", true), ("graph absent", false)] {
        let dir = TempDir::new("recovery-switched");
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        prepare(&registry);
        registry.set_graph_state(1, StoreState::Published, Some("identity")).unwrap();
        let graph = state.join("graphs/identity.db");
        let files = ["identity.search.db", "identity.search-delta.db", "identity.search-1.db", "identity.search-1-delta.db", "identity.search-2.db", "identity.search-2-delta.db"].map(|name| state.join("graphs").join(name));
        fixture(&graph);
        for file in &files { fixture(file); }
        assert_eq!(registry.switch_search_index(1, &files[2]).unwrap(), 1, "{case}: first switch");
        assert_eq!(registry.switch_search_index(1, &files[4]).unwrap(), 2, "{case}: second switch");
        if !graph_present { std::fs::remove_file(&graph).unwrap(); }
        let findings = registry.recovery_findings().unwrap();
        for file in files {
            assert!(!findings.contains(&RecoveryFinding::UnnamedFile { path: file.clone() }), "{case}: {} is named", file.display());
        }
    }
}

#[test]
fn rebuild_takes_highest_search_generation() {
    for (case, switched, generation) in [("switched with gap", true, 3), ("no switched file", false, 0)] {
        let dir = TempDir::new("rebuild-search");
        let state = dir.join("state");
        let graph = state.join("graphs/3744dda7f330464fb5540252e29b251d7a21546fd38d4de8a29c46ad6359e84c.db");
        let zero = state.join("graphs/3744dda7f330464fb5540252e29b251d7a21546fd38d4de8a29c46ad6359e84c.search.db");
        let one = state.join("graphs/3744dda7f330464fb5540252e29b251d7a21546fd38d4de8a29c46ad6359e84c.search-1.db");
        let three = state.join("graphs/3744dda7f330464fb5540252e29b251d7a21546fd38d4de8a29c46ad6359e84c.search-3.db");
        assert_eq!(search_generation_path(&graph, 3), three, "{case}: generation path");
        std::fs::create_dir_all(graph.parent().unwrap()).unwrap();
        let store = Store::open_writer(&graph).unwrap();
        let fields = GraphIdentityFields { store_format: ::store::schema::STORE_SCHEMA_VERSION, extraction_version: 28, repository: "repo".into(), commit: "commit".into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() };
        store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields), 1).unwrap();
        drop(store);
        if switched { fixture(&one); fixture(&three); }
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        assert_eq!(registry.adopt_graph(&graph, 101).unwrap(), 1, "{case}: adopted");
        let read = registry.read().unwrap();
        let expected = if switched { (three, generation, vec![zero, one]) } else { (zero, generation, vec![]) };
        assert_eq!(view(&read.graphs[0]), expected, "{case}: adopted search view");
    }
}
