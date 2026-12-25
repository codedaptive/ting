// codechi:test zit
use store::identity::{GraphIdentityFields, IdentityRecord, OwnGeneration, OwnGenerationInputs};
use store::layer_file::LayerBelow;
use store::registry::{OwnLayerKey, PreparingGraph, RecoveryFinding, Registry, RegistryStore, StoreState};
use store::{IndexCompletion, LayeredStore, Store, StoreBatch};
use crate::temp_dir::TempDir;

fn graph() -> PreparingGraph {
    PreparingGraph { repository: "repo".into(), branch: "main".into(), commit: "commit".into(), parent: Some("parent".into()), scope_digest: "scope".into() }
}

#[test]
fn recovery_findings() {
    let identity = "6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65";
    for (case, place, incomplete, finished) in [("preparing path", "preparing/1.db", false, false), ("named identity", "identity", false, true), ("wrong identity", "other", false, false), ("named incomplete", "identity", true, false)] {
        let dir = TempDir::new("find-publishing");
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        registry.prepare_graph(&graph()).unwrap();
        registry.set_graph_state(1, StoreState::Publishing, Some(identity)).unwrap();
        let path = if place == "preparing/1.db" { state.join("graphs/preparing/1.db") } else { state.join("graphs").join(format!("{identity}.db")) };
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let fields = GraphIdentityFields { store_format: 15, extraction_version: 28, repository: if place == "other" { "other" } else { "repo" }.into(), commit: "commit".into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() };
        let prepared = state.join("graphs/preparing/1.db");
        std::fs::create_dir_all(prepared.parent().unwrap()).unwrap();
        let store = Store::open_writer(&prepared).unwrap();
        store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields), 1).unwrap();
        if incomplete { store.begin_index_job(2).unwrap(); }
        drop(store);
        if path != prepared { std::fs::rename(&prepared, &path).unwrap(); }
        let expected = if finished { RecoveryFinding::PublishingFinished { store: RegistryStore::Graph(1) } } else { RecoveryFinding::PublishingUnfinished { store: RegistryStore::Graph(1) } };
        assert_eq!(registry.recovery_findings().unwrap(), vec![expected], "{case}");
    }
    for (case, number, incomplete, expected_finished) in [("generation matching", Some(1), false, true), ("generation missing", None, false, false), ("generation mismatched", Some(2), false, false), ("generation incomplete", Some(1), true, false), ("generation gapped depths", Some(1), false, false)] {
        let dir = TempDir::new("find-generation");
        let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
        let folder = dir.join("folder");
        std::fs::create_dir_all(folder.join(".ccting")).unwrap();
        let key = OwnLayerKey { folder: folder.to_str().unwrap().into(), index_folder: ".ccting".into() };
        registry.prepare_own_generation(&key, &[]).unwrap();
        registry.set_generation_state(&key, 1, StoreState::Publishing).unwrap();
        if let Some(number) = number {
            let path = folder.join(format!(".ccting/ccting-own-{number}.db"));
            let base = Store::open_writer(&dir.index()).unwrap();
            let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
            let layers_below = if case == "generation gapped depths" { vec![LayerBelow { depth: 2, identity: "pin".into(), commit: "commit".into(), scope_digest: "scope".into() }] } else { vec![] };
            let record = IdentityRecord::Own { generation: OwnGeneration { folder: key.folder.clone(), index_folder: key.index_folder.clone(), generation: number }, inputs: OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None }, layers_below };
            layer.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
            if case == "generation gapped depths" { assert_eq!(layer.own_completion().unwrap(), IndexCompletion::Complete, "{case}"); }
            if incomplete { layer.begin_index_job(2).unwrap(); }
            drop(layer);
            if number == 2 { std::fs::rename(path, folder.join(".ccting/ccting-own-1.db")).unwrap(); }
        }
        let store = RegistryStore::Generation { key, generation: 1 };
        let expected = if expected_finished { RecoveryFinding::PublishingFinished { store } } else { RecoveryFinding::PublishingUnfinished { store } };
        assert_eq!(registry.recovery_findings().unwrap(), vec![expected], "{case}");
    }
    let dir = TempDir::new("finding-order");
    let state = dir.join("state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    for _ in 0..3 { registry.prepare_graph(&graph()).unwrap(); }
    registry.set_graph_state(2, StoreState::Retiring, None).unwrap();
    registry.set_graph_state(3, StoreState::Published, Some("missing")).unwrap();
    let a = OwnLayerKey { folder: "/a".into(), index_folder: ".ccting".into() };
    let z = OwnLayerKey { folder: "/z".into(), index_folder: ".ccting".into() };
    for key in [&z, &a] {
        registry.prepare_own_generation(key, &["missing".into()]).unwrap();
        registry.set_current_generation(key, Some(1)).unwrap();
    }
    let graphs = state.join("graphs");
    std::fs::create_dir_all(graphs.join("preparing")).unwrap();
    for name in ["1.db", "1.search.db"] { rusqlite::Connection::open(graphs.join("preparing").join(name)).unwrap().execute("CREATE TABLE fixture (value INTEGER)", []).unwrap(); }
    for name in ["a.db", "a.search.db", "orphan.search.db", "ignored.db-wal", "ignored.db-shm"] { std::fs::write(graphs.join(name), b"file").unwrap(); }
    assert_eq!(registry.recovery_findings().unwrap(), vec![
        RecoveryFinding::Preparing { store: RegistryStore::Graph(1) },
        RecoveryFinding::Retiring { store: RegistryStore::Graph(2) },
        RecoveryFinding::MissingFile { store: RegistryStore::Graph(3), pinned_by: vec![a.clone(), z.clone()] },
        RecoveryFinding::Preparing { store: RegistryStore::Generation { key: a, generation: 1 } },
        RecoveryFinding::Preparing { store: RegistryStore::Generation { key: z, generation: 1 } },
        RecoveryFinding::UnnamedFile { path: graphs.join("a.db") },
        RecoveryFinding::UnnamedFile { path: graphs.join("orphan.search.db") },
    ], "ordered findings and suppressed search and sidecars");
}

#[test]
fn recovery_findings_search_tiers() {
    let identity = "6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65";
    let dir = TempDir::new("finding-search-tiers");
    let state = dir.join("state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    registry.prepare_graph(&graph()).unwrap();
    registry.set_graph_state(1, StoreState::Published, Some(identity)).unwrap();
    registry.prepare_graph(&graph()).unwrap();
    registry.set_graph_state(2, StoreState::Published, Some("missing")).unwrap();
    let graphs = state.join("graphs");
    std::fs::create_dir_all(&graphs).unwrap();
    let fields = GraphIdentityFields { store_format: 15, extraction_version: 28, repository: "repo".into(), commit: "commit".into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() };
    let store = Store::open_writer(&graphs.join(format!("{identity}.db"))).unwrap();
    store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields), 1).unwrap();
    drop(store);
    let folder = dir.join("folder");
    let index = folder.join(".ccting");
    std::fs::create_dir_all(&index).unwrap();
    let key = OwnLayerKey { folder: folder.to_str().unwrap().into(), index_folder: ".ccting".into() };
    registry.prepare_own_generation(&key, &[]).unwrap();
    std::fs::write(index.join("ccting-own-1.db"), b"file").unwrap();
    let kept = [graphs.join(format!("{identity}.search-delta.db")), graphs.join(format!("{identity}.search-base-1.db")), index.join("ccting-own-1.search-delta.db"), graphs.join("missing.search-delta.db")];
    let orphans = [index.join("ccting-own-2.search-delta.db"), graphs.join("other.search-delta.db")];
    for path in kept.iter().chain(&orphans) { std::fs::write(path, b"file").unwrap(); }
    assert_eq!(registry.recovery_findings().unwrap(), vec![
        RecoveryFinding::MissingFile { store: RegistryStore::Graph(2), pinned_by: vec![] },
        RecoveryFinding::Preparing { store: RegistryStore::Generation { key, generation: 1 } },
        RecoveryFinding::UnnamedFile { path: orphans[0].clone() },
        RecoveryFinding::UnnamedFile { path: orphans[1].clone() },
    ], "only the tiers of no store file and no registered graph");
    for (paths, removed) in [(&kept[..], false), (&orphans[..], true)] {
        for path in paths {
            assert_eq!(registry.remove_unnamed_file(path).unwrap(), removed, "{}", path.display());
            assert_eq!(path.exists(), !removed, "{}", path.display());
        }
    }
}

#[test]
fn remove_unnamed_file() {
    let dir = TempDir::new("remove-unnamed");
    let state = dir.join("state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    registry.prepare_graph(&graph()).unwrap();
    let named = state.join("graphs/preparing/1.db");
    let unnamed = state.join("graphs/loose.db");
    let search = state.join("graphs/loose.search.db");
    let tiers = [state.join("graphs/loose.search-delta.db"), state.join("graphs/loose.search-base-1.db")];
    let outside = dir.join("outside.db");
    std::fs::create_dir_all(named.parent().unwrap()).unwrap();
    for path in [&named, &unnamed, &search, &tiers[0], &tiers[1], &outside] { std::fs::write(path, b"file").unwrap(); }
    for (case, path, expected) in [("named", &named, false), ("outside", &outside, false), ("unnamed", &unnamed, true)] {
        assert_eq!(registry.remove_unnamed_file(path).unwrap(), expected, "{case}");
        assert_eq!(path.exists(), !expected, "{case}");
    }
    assert!(!search.exists(), "search removed with store");
    assert!(tiers.iter().all(|path| !path.exists()), "search tiers removed with store");
    for path in [&search, &tiers[0], &tiers[1]] { std::fs::write(path, b"file").unwrap(); }
    assert!(registry.remove_unnamed_file(&search).unwrap(), "orphan search");
    assert!(!search.exists() && tiers.iter().all(|path| !path.exists()), "search tiers removed with orphan search");
    for path in [&search, &tiers[0], &tiers[1]] { std::fs::write(path, b"file").unwrap(); }
    assert!(registry.remove_unnamed_file(&tiers[0]).unwrap(), "orphan tier");
    assert!(!search.exists() && tiers.iter().all(|path| !path.exists()), "search family removed with orphan tier");
}
