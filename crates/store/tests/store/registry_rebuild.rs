// codechi:test zit
use store::identity::{graph_identity, GraphIdentityFields, IdentityRecord, OwnGeneration, OwnGenerationInputs, RecordedIdentity};
use store::layer_file::{LayerBelow, LayerFileReads};
use store::location::own_generation_numbers;
use store::registry::{OwnLayerKey, PreparingGraph, RecoveryFinding, Registry, StoreState};
use store::{IndexCompletion, LayeredStore, Store, StoreBatch, StoreError};
use crate::temp_dir::TempDir;

fn fields() -> GraphIdentityFields {
    GraphIdentityFields { store_format: 15, extraction_version: 28, repository: "repo".into(), commit: "commit".into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() }
}

#[test]
fn open_rebuilding() {
    for (case, rebuilt_at, graph_count) in [
        ("garbage", Some(1234), 0), ("version", Some(1234), 0), ("good", Some(100), 1),
        ("missing with own generation", Some(1234), 0), ("missing empty", Some(1234), 0),
    ] {
        let dir = TempDir::new("registry-rebuild");
        let state = dir.join("state");
        std::fs::create_dir_all(&state).unwrap();
        let file = state.join("ccting-graphs.db");
        if case == "garbage" { std::fs::write(&file, b"not sqlite").unwrap(); }
        if case == "version" || case == "good" {
            let registry = Registry::open_rebuilding(&state, 100).unwrap();
            if case == "good" {
                registry.prepare_graph(&PreparingGraph { repository: "repo".into(), branch: "main".into(), commit: "commit".into(), parent: None, scope_digest: "scope".into() }).unwrap();
            }
            drop(registry);
            if case == "version" {
                let connection = rusqlite::Connection::open(&file).unwrap();
                connection.execute("UPDATE _storagekit_migrations SET version = 1 WHERE kit_id = 'tessera.registry'", []).unwrap();
                connection.execute("DROP TABLE registry_leases", []).unwrap();
            }
        }
        let key = OwnLayerKey { folder: dir.join("folder").to_str().unwrap().into(), index_folder: ".ccting".into() };
        if case == "missing with own generation" { create_generation(&dir, &key, 1, true, &[]); }
        let registry = Registry::open_rebuilding(&state, 1234).unwrap();
        let read = registry.read().unwrap();
        assert_eq!(read.rebuilt_at, rebuilt_at, "{case}");
        assert_eq!(read.graphs.len(), graph_count, "{case}");
        assert!(read.own_layers.is_empty(), "{case}");
        assert!(read.leases.is_empty(), "{case}");
        if case == "good" {
            assert_eq!(read.graphs[0].graph_id, 1, "{case}");
            assert_eq!(read.graphs[0].branches, ["main"], "{case}");
        }
        if case == "missing with own generation" {
            assert!(registry.recovery_findings().unwrap().is_empty(), "{case}: folder not recorded yet");
            assert_eq!(registry.adopt_own_layer(&key, 1235).unwrap(), Some(1), "{case}: adopt folder");
            assert_eq!(registry.read().unwrap().own_layers[0].current_generation, Some(1), "{case}: current");
        }
    }
}

#[test]
fn open_missing_registry() {
    for case in ["lost registry", "missing folder"] {
        let dir = TempDir::new("registry-lost");
        let state = dir.join("state");
        let graph = state.join("graphs/6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65.db");
        if case == "lost registry" {
            std::fs::create_dir_all(graph.parent().unwrap()).unwrap();
            let store = Store::open_writer(&graph).unwrap();
            store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields()), 1).unwrap();
        }
        let registry_file = state.join("ccting-graphs.db");
        assert!(matches!(Registry::open(&state), Err(StoreError::NoIndex { path }) if path == registry_file), "{case}");
        assert!(!registry_file.exists(), "{case}: registry remains absent");
        if case == "missing folder" {
            assert!(!state.exists(), "{case}: state folder remains absent");
        } else {
            assert!(graph.is_file(), "{case}: graph retained");
            let registry = Registry::open_rebuilding(&state, 1234).unwrap();
            assert_eq!(registry.read().unwrap().rebuilt_at, Some(1234), "{case}");
            assert_eq!(registry.recovery_findings().unwrap(), vec![RecoveryFinding::Unadopted { path: graph, rebuilt_at: 1234 }], "{case}");
        }
    }
    for case in ["zero-byte registry", "unversioned SQLite registry"] {
        let dir = TempDir::new("registry-unversioned");
        let state = dir.join("state");
        std::fs::create_dir_all(&state).unwrap();
        let file = state.join("ccting-graphs.db");
        if case == "zero-byte registry" {
            std::fs::write(&file, b"").unwrap();
            assert_eq!(std::fs::metadata(&file).unwrap().len(), 0, "{case}: fixture");
        } else {
            let connection = rusqlite::Connection::open(&file).unwrap();
            connection.execute("CREATE TABLE unrelated (value TEXT)", []).unwrap();
            connection.execute("INSERT INTO unrelated VALUES ('kept')", []).unwrap();
        }
        let original_length = std::fs::metadata(&file).unwrap().len();
        assert!(matches!(Registry::open(&state), Err(StoreError::NoIndex { path }) if path == file), "{case}");
        assert_eq!(std::fs::metadata(&file).unwrap().len(), original_length, "{case}: file length unchanged");
        if case == "unversioned SQLite registry" {
            let connection = rusqlite::Connection::open(&file).unwrap();
            let count: i64 = connection.query_row("SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'registry_graphs'", [], |row| row.get(0)).unwrap();
            assert_eq!(count, 0, "{case}: no registry schema written");
            let value: String = connection.query_row("SELECT value FROM unrelated", [], |row| row.get(0)).unwrap();
            assert_eq!(value, "kept", "{case}: unrelated data unchanged");
        }
        let registry = Registry::open_rebuilding(&state, 1234).unwrap();
        assert_eq!(registry.read().unwrap().rebuilt_at, Some(1234), "{case}: rebuilt");
    }
}

#[cfg(unix)]
#[test]
fn registry_file_removed_or_replaced() {
    for case in ["removed", "replaced", "removed then rebuilt"] {
        let dir = TempDir::new("registry-replaced");
        let state = dir.join("state");
        let file = state.join("ccting-graphs.db");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        registry.prepare_graph(&PreparingGraph { repository: "original".into(), branch: "old".into(), commit: "commit".into(), parent: None, scope_digest: "scope".into() }).unwrap();
        let replacement_file = dir.join("replacement/ccting-graphs.db");
        if case == "replaced" {
            let replacement = Registry::open_rebuilding(&dir.join("replacement"), 200).unwrap();
            replacement.prepare_graph(&PreparingGraph { repository: "replacement".into(), branch: "kept".into(), commit: "other".into(), parent: None, scope_digest: "scope".into() }).unwrap();
            drop(replacement);
        }
        for name in ["ccting-graphs.db-wal", "ccting-graphs.db-shm"] {
            let sidecar = state.join(name);
            if sidecar.exists() { std::fs::remove_file(sidecar).unwrap(); }
        }
        if case == "replaced" { std::fs::rename(&replacement_file, &file).unwrap(); }
        else { std::fs::remove_file(&file).unwrap(); }
        let graph = PreparingGraph { repository: "original".into(), branch: "not-written".into(), commit: "commit".into(), parent: None, scope_digest: "scope".into() };
        assert!(matches!(registry.prepare_graph(&graph), Err(StoreError::RegistryReplaced { path }) if path == file), "{case}: prepare rejected");
        if case == "removed" {
            assert!(!file.exists(), "{case}: registry not recreated");
            let rebuilt = Registry::open_rebuilding(&state, 300).unwrap().read().unwrap();
            assert_eq!(rebuilt.rebuilt_at, Some(300), "{case}: rebuilt timestamp");
            assert!(rebuilt.graphs.is_empty(), "{case}: old graph not restored");
        } else if case == "removed then rebuilt" {
            assert!(!file.exists(), "{case}: registry not recreated by stale handle");
            let rebuilt = Registry::open_rebuilding(&state, 300).unwrap();
            assert_eq!(rebuilt.read().unwrap().rebuilt_at, Some(300), "{case}: rebuilt timestamp");
            assert!(matches!(registry.prepare_graph(&graph), Err(StoreError::RegistryReplaced { path }) if path == file), "{case}: prepare still rejected");
            assert!(matches!(registry.read(), Err(StoreError::RegistryReplaced { path }) if path == file), "{case}: read still rejected");
            let fresh = Registry::open(&state).unwrap().read().unwrap();
            assert_eq!(fresh.rebuilt_at, Some(300), "{case}: fresh rebuilt timestamp");
            assert!(fresh.graphs.is_empty(), "{case}: stale handle wrote no graph");
        } else {
            assert!(matches!(registry.read(), Err(StoreError::RegistryReplaced { path }) if path == file), "{case}: read rejected");
            let fresh = Registry::open(&state).unwrap().read().unwrap();
            assert_eq!(fresh.rebuilt_at, Some(200), "{case}: replacement timestamp");
            assert_eq!(fresh.graphs.len(), 1, "{case}: replacement graph count");
            assert_eq!(fresh.graphs[0].graph_id, 1, "{case}: replacement graph id");
            assert_eq!(fresh.graphs[0].repository, "replacement", "{case}: replacement repository");
            assert_eq!(fresh.graphs[0].commit, "other", "{case}: replacement commit");
            assert_eq!(fresh.graphs[0].branches, ["kept"], "{case}: replacement branches");
        }
    }
}

#[cfg(windows)]
#[test]
fn registry_replace_refused_under_live_handle() {
    let dir = TempDir::new("registry-replaced");
    let state = dir.join("state");
    let file = state.join("ccting-graphs.db");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    registry.prepare_graph(&PreparingGraph { repository: "original".into(), branch: "old".into(), commit: "commit".into(), parent: None, scope_digest: "scope".into() }).unwrap();
    let replacement_file = dir.join("replacement/ccting-graphs.db");
    let replacement = Registry::open_rebuilding(&dir.join("replacement"), 200).unwrap();
    replacement.prepare_graph(&PreparingGraph { repository: "replacement".into(), branch: "kept".into(), commit: "other".into(), parent: None, scope_digest: "scope".into() }).unwrap();
    drop(replacement);
    let before = std::fs::read(&file).unwrap();
    assert!(std::fs::rename(&replacement_file, &file).is_err(), "rename refused");
    assert_eq!(std::fs::read(&file).unwrap(), before, "registry bytes unchanged");
    let state = registry.read().unwrap();
    assert_eq!(state.graphs.len(), 1, "live handle graph count");
    assert_eq!(state.graphs[0].repository, "original", "live handle still reads");
}

#[cfg(unix)]
#[test]
fn registry_read_when_folder_is_inaccessible() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TempDir::new("registry-inaccessible");
    let state = dir.join("state");
    let file = state.join("ccting-graphs.db");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    registry.prepare_graph(&PreparingGraph { repository: "repo".into(), branch: "main".into(), commit: "commit".into(), parent: None, scope_digest: "scope".into() }).unwrap();
    std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o000)).unwrap();
    let denied = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| registry.read()));
    let restored = std::fs::set_permissions(&state, std::fs::Permissions::from_mode(0o755));
    let after = if restored.is_ok() { Some(registry.read()) } else { None };
    assert!(restored.is_ok(), "folder permissions restored: {restored:?}");
    assert!(matches!(denied, Ok(Err(StoreError::Unreadable { path, .. })) if path == file), "inaccessible registry is unreadable");
    let read = after.unwrap().unwrap();
    assert_eq!(read.graphs.len(), 1, "same handle works after permissions restored");
    assert_eq!(read.graphs[0].branches, ["main"], "same handle retains the graph");
}

#[test]
fn adopt_graph() {
    let dir = TempDir::new("adopt-graph");
    let state = dir.join("state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    let file = state.join("graphs/6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65.db");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let store = Store::open_writer(&file).unwrap();
    store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields()), 1).unwrap();
    drop(store);
    assert_eq!(registry.adopt_graph(&file, 101).unwrap(), 1);
    assert_eq!(registry.adopt_graph(&file, 202).unwrap(), 1);
    let read = registry.read().unwrap();
    assert_eq!(read.graphs.len(), 1);
    let graph = &read.graphs[0];
    assert_eq!(graph.identity.as_deref(), Some("6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65"));
    assert_eq!((graph.repository.as_str(), graph.commit.as_str(), graph.parent.as_deref(), graph.scope_digest.as_str()), ("repo", "commit", Some("parent"), "scope"));
    assert_eq!(graph.state, StoreState::Published);
    assert_eq!(graph.search_index_file, state.join("graphs/6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65.search.db"));
    assert!(graph.branches.is_empty());
    assert_eq!(graph.last_used_at, Some(202));
    for (case, name, expected) in [
        ("identity-shaped wrong name", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa.db", "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        ("non-identity name", "wrong.db", "wrong"),
    ] {
        let wrong = state.join("graphs").join(name);
        std::fs::copy(&file, &wrong).unwrap();
        assert!(matches!(registry.adopt_graph(&wrong, 303), Err(StoreError::IncompatibleStore { path, expected: actual, .. }) if path == wrong && actual == expected), "{case}");
    }
    let missing = state.join("graphs/missing.db");
    assert!(matches!(registry.adopt_graph(&missing, 303), Err(StoreError::NoIndex { path }) if path == missing), "missing");
    assert_eq!(registry.read().unwrap(), read);
}

#[test]
fn adopt_own_layer() {
    for (case, incomplete, gapped, expected, retained) in [("finished", false, false, Some(1), true), ("unfinished", true, false, None, false), ("gapped depths", false, true, None, false)] {
        let dir = TempDir::new("adopt-own");
        let state = dir.join("state");
        std::fs::create_dir_all(&state).unwrap();
        std::fs::write(state.join("ccting-graphs.db"), b"broken").unwrap();
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        let folder = dir.join("folder");
        std::fs::create_dir_all(folder.join(".ccting")).unwrap();
        let key = OwnLayerKey { folder: folder.to_str().unwrap().into(), index_folder: ".ccting".into() };
        let file = folder.join(".ccting/ccting-own-1.db");
        let base = Store::open_writer(&dir.index()).unwrap();
        let layer = LayeredStore::create(&file, Box::new(base)).unwrap();
        let layers_below = if gapped { vec![LayerBelow { depth: 2, identity: "pin".into(), commit: "commit".into(), scope_digest: "scope".into() }] } else { vec![] };
        let record = IdentityRecord::Own { generation: OwnGeneration { folder: key.folder.clone(), index_folder: key.index_folder.clone(), generation: 1 }, inputs: OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None }, layers_below };
        layer.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
        if incomplete { layer.begin_index_job(2).unwrap(); }
        if gapped {
            assert_eq!(layer.own_completion().unwrap(), IndexCompletion::Complete, "{case}: completion");
            assert_eq!(LayerFileReads::layer_identity(&layer).unwrap().recorded, Some(RecordedIdentity::Own {
                generation: OwnGeneration { folder: key.folder.clone(), index_folder: ".ccting".into(), generation: 1 },
                inputs: OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None },
            }), "{case}: identity");
        }
        drop(layer);
        assert_eq!(registry.adopt_own_layer(&key, 200).unwrap(), expected, "{case}");
        let read = registry.read().unwrap();
        assert_eq!(read.own_layers[0].current_generation, expected, "{case}");
        assert_eq!(file.exists(), retained, "{case}");
        if retained {
            assert_eq!(read.own_layers[0].generations[0].state, StoreState::Published, "{case}");
            assert_eq!(read.own_layers[0].generations[0].search_index_file, folder.join(".ccting/ccting-own-1.search.db"), "{case}");
        } else { assert!(read.own_layers[0].generations.is_empty(), "{case}"); }
        assert!(!registry.recovery_findings().unwrap().contains(&RecoveryFinding::Unadopted { path: file, rebuilt_at: 100 }), "{case}");
    }
}

#[cfg(windows)]
#[test]
fn adopt_own_layer_matches_the_win32_namespace_spelling() {
    for stored_prefixed in [true, false] {
        let dir = TempDir::new("adopt-own-namespace");
        let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
        let folder = dir.join("folder");
        std::fs::create_dir_all(&folder).unwrap();
        let canonical = std::fs::canonicalize(&folder).unwrap();
        let text = canonical.to_str().unwrap();
        let standard = text.strip_prefix(r"\\?\").unwrap_or(text);
        let prefixed = format!(r"\\?\{standard}");
        let (stored, adopted) = if stored_prefixed {
            (prefixed.as_str(), standard)
        } else {
            (standard, prefixed.as_str())
        };
        let stored_key = OwnLayerKey { folder: stored.into(), index_folder: ".ccting".into() };
        let adopted_key = OwnLayerKey { folder: adopted.into(), index_folder: ".ccting".into() };
        assert_eq!(registry.prepare_own_generation(&stored_key, &[]).unwrap(), 1);
        create_generation(&dir, &stored_key, 1, true, &[]);
        assert_eq!(registry.adopt_own_layer(&adopted_key, 200).unwrap(), Some(1), "stored prefixed: {stored_prefixed}");
        let read = registry.read().unwrap();
        assert_eq!(read.own_layers.len(), 1, "stored prefixed: {stored_prefixed}");
        assert_eq!(read.own_layers[0].key.folder, stored, "stored prefixed: {stored_prefixed}");
    }
}

fn create_generation(dir: &TempDir, key: &OwnLayerKey, number: u64, finished: bool, pins: &[(&str, &str)]) {
    let index = std::path::Path::new(&key.folder).join(&key.index_folder);
    std::fs::create_dir_all(&index).unwrap();
    let base = Store::open_writer(&dir.index()).unwrap();
    let layer = LayeredStore::create(&index.join(format!("ccting-own-{number}.db")), Box::new(base)).unwrap();
    let layers_below = (1u32..).zip(pins).map(|(depth, (identity, commit))| LayerBelow { depth, identity: (*identity).into(), commit: (*commit).into(), scope_digest: "scope".into() }).collect();
    let record = IdentityRecord::Own { generation: OwnGeneration { folder: key.folder.clone(), index_folder: key.index_folder.clone(), generation: number }, inputs: OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None }, layers_below };
    layer.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
    if !finished { layer.begin_index_job(2).unwrap(); }
}

#[test]
fn adopt_own_layer_selection() {
    let identity = "6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65";
    for case in ["mixed", "missing pin", "unreadable pin", "mismatched pin", "finished with garbage", "garbage alone"] {
        let dir = TempDir::new("adopt-selection");
        let state = dir.join("state");
        std::fs::create_dir_all(&state).unwrap();
        std::fs::write(state.join("ccting-graphs.db"), b"broken").unwrap();
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        let folder = dir.join("folder");
        let key = OwnLayerKey { folder: folder.to_str().unwrap().into(), index_folder: ".ccting".into() };
        let graph = state.join("graphs/6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65.db");
        if case == "mixed" {
            std::fs::create_dir_all(graph.parent().unwrap()).unwrap();
            let store = Store::open_writer(&graph).unwrap();
            store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields()), 1).unwrap();
            drop(store);
            create_generation(&dir, &key, 1, false, &[]);
            create_generation(&dir, &key, 2, true, &[]);
            create_generation(&dir, &key, 3, true, &[(identity, "commit")]);
            create_generation(&dir, &key, 4, false, &[]);
            assert_eq!(registry.adopt_own_layer(&key, 200).unwrap(), Some(3), "{case}");
            let read = registry.read().unwrap();
            assert_eq!(read.own_layers[0].current_generation, Some(3), "{case}");
            assert_eq!(read.own_layers[0].generations.iter().map(|g| (g.generation, g.state.clone())).collect::<Vec<_>>(), vec![(2, StoreState::Published), (3, StoreState::Published)], "{case}");
            assert_eq!(read.own_layers[0].generations[1].pins, ["6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65"], "{case}");
            assert_eq!(read.graphs.len(), 1, "{case}");
            assert_eq!(read.graphs[0].identity.as_deref(), Some("6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65"), "{case}");
            let lower = folder.join(".ccting/ccting-own-1.db");
            assert!(lower.is_file(), "{case} lower unfinished remains");
            assert!(!folder.join(".ccting/ccting-own-4.db").exists(), "{case} higher unfinished discarded");
            assert!(registry.recovery_findings().unwrap().contains(&RecoveryFinding::Unadopted { path: lower, rebuilt_at: 100 }), "{case}");
            assert_eq!(registry.prepare_own_generation(&key, &[]).unwrap(), 5, "{case} next generation");
        } else if matches!(case, "finished with garbage" | "garbage alone") {
            let index = folder.join(".ccting");
            std::fs::create_dir_all(&index).unwrap();
            let number = if case == "finished with garbage" {
                create_generation(&dir, &key, 1, true, &[]);
                2
            } else {
                1
            };
            let garbage = index.join(format!("ccting-own-{number}.db"));
            std::fs::write(&garbage, vec![b'x'; 4096]).unwrap();
            let finished = if number == 2 { Some(std::fs::read(index.join("ccting-own-1.db")).unwrap()) } else { None };
            let expected = if number == 2 { Some(1) } else { None };
            assert_eq!(registry.adopt_own_layer(&key, 200).unwrap(), expected, "{case}");
            assert_eq!(registry.read().unwrap().own_layers[0].current_generation, expected, "{case}");
            assert_eq!(std::fs::read(&garbage).unwrap(), vec![b'x'; 4096], "{case}");
            if let Some(before) = finished {
                assert_eq!(std::fs::read(index.join("ccting-own-1.db")).unwrap(), before, "{case}");
            }
            assert_eq!(registry.prepare_own_generation(&key, &[]).unwrap(), number + 1, "{case} next generation");
        } else {
            if case == "unreadable pin" || case == "mismatched pin" {
                std::fs::create_dir_all(graph.parent().unwrap()).unwrap();
                if case == "unreadable pin" { std::fs::write(&graph, b"not a database").unwrap(); }
                else {
                    let path = state.join("graphs/prepared.db");
                    let store = Store::open_writer(&path).unwrap();
                    store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(GraphIdentityFields { commit: "other".into(), ..fields() }), 1).unwrap();
                    drop(store);
                    std::fs::rename(path, &graph).unwrap();
                }
            }
            create_generation(&dir, &key, 1, true, &[(identity, "commit")]);
            let result = registry.adopt_own_layer(&key, 200);
            assert!(matches!(&result, Ok(None)), "{case}: {result:?}");
            let read = registry.read().unwrap();
            assert_eq!(read.own_layers[0].current_generation, None, "{case}");
            assert!(read.graphs.is_empty(), "{case}");
            assert_eq!(read.own_layers[0].generations[0].state, StoreState::Published, "{case}");
            assert!(folder.join(".ccting/ccting-own-1.db").is_file(), "{case}");
            assert_eq!(graph.is_file(), case != "missing pin", "{case}: pin file retained");
        }
    }
}

#[test]
fn adopt_own_layer_after_another_folder() {
    let dir = TempDir::new("adopt-later");
    let state = dir.join("state");
    std::fs::create_dir_all(&state).unwrap();
    std::fs::write(state.join("ccting-graphs.db"), b"broken").unwrap();
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    let a = OwnLayerKey { folder: dir.join("a").to_str().unwrap().into(), index_folder: ".ccting".into() };
    let b = OwnLayerKey { folder: dir.join("b").to_str().unwrap().into(), index_folder: ".ccting".into() };
    let first = GraphIdentityFields { commit: "other".into(), ..fields() };
    let first_identity = graph_identity(&first);
    let second_identity = "6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65";
    let graphs = state.join("graphs");
    std::fs::create_dir_all(&graphs).unwrap();
    for (identity, record) in [(first_identity.as_str(), first), (second_identity, fields())] {
        let store = Store::open_writer(&graphs.join(format!("{identity}.db"))).unwrap();
        store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(record), 1).unwrap();
    }
    create_generation(&dir, &a, 1, true, &[(first_identity.as_str(), "other")]);
    create_generation(&dir, &b, 1, true, &[(first_identity.as_str(), "other"), (second_identity, "commit")]);
    assert_eq!(registry.adopt_own_layer(&a, 200).unwrap(), Some(1), "folder A");
    let after_a = registry.read().unwrap();
    assert_eq!(after_a.graphs.len(), 1, "folder A");
    assert_eq!(after_a.graphs[0].graph_id, 1, "folder A");
    let unadopted = graphs.join("6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65.db");
    let findings = registry.recovery_findings().unwrap();
    assert!(findings.contains(&RecoveryFinding::Unadopted { path: unadopted.clone(), rebuilt_at: 100 }), "folder B graph held for grace");
    assert!(!findings.contains(&RecoveryFinding::UnnamedFile { path: unadopted }), "folder B graph is not unnamed");
    assert_eq!(registry.adopt_own_layer(&b, 300).unwrap(), Some(1), "folder B");
    let after_b = registry.read().unwrap();
    assert_eq!(after_b.graphs.len(), 2, "folder B");
    assert_eq!(after_b.graphs[0].graph_id, 1, "shared graph row reused");
    assert_eq!(after_b.graphs[1].graph_id, 2, "folder B graph adopted");
    assert_eq!(after_b.graphs[1].identity.as_deref(), Some("6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65"), "folder B graph");
    assert_eq!(after_b.own_layers.iter().map(|layer| layer.current_generation).collect::<Vec<_>>(), [Some(1), Some(1)], "both folders current");
}

#[test]
fn generation_numbers() {
    let dir = TempDir::new("generation-numbers");
    let folder = dir.join("index");
    assert_eq!(own_generation_numbers(&folder).unwrap(), Vec::<u64>::new(), "missing");
    std::fs::create_dir_all(&folder).unwrap();
    for name in ["ccting-own-10.db", "ccting-own-2.db", "ccting-own-1.db", "ccting-own-01.db", "ccting-own-3.search.db", "ccting-own-4.db-wal"] { std::fs::write(folder.join(name), b"").unwrap(); }
    assert_eq!(own_generation_numbers(&folder).unwrap(), vec![1, 2, 10], "canonical sorted");
}
