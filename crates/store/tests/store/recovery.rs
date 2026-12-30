// codechi:test zit
use store::identity::{GraphIdentityFields, IdentityRecord, OwnGeneration, OwnGenerationInputs};
use store::layer_file::LayerBelow;
use store::registry::{JobTarget, OwnLayerKey, PreparingGraph, RecoveryFinding, Registry, RegistryStore, StoreState};
use store::{IndexCompletion, LayeredStore, Store, StoreBatch};
use crate::temp_dir::TempDir;

fn graph() -> PreparingGraph {
    PreparingGraph { repository: "repo".into(), branch: "main".into(), commit: "commit".into(), parent: Some("parent".into()), scope_digest: "scope".into() }
}

#[test]
fn recovery_findings() {
    let identity = "3744dda7f330464fb5540252e29b251d7a21546fd38d4de8a29c46ad6359e84c";
    for (case, place, incomplete, finished) in [("preparing path", "preparing/1.db", false, false), ("named identity", "identity", false, true), ("wrong identity", "other", false, false), ("named incomplete", "identity", true, false)] {
        let dir = TempDir::new("find-publishing");
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        registry.prepare_graph(&graph()).unwrap();
        registry.set_graph_state(1, StoreState::Publishing, Some(identity)).unwrap();
        let path = if place == "preparing/1.db" { state.join("graphs/preparing/1.db") } else { state.join("graphs").join(format!("{identity}.db")) };
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let fields = GraphIdentityFields { store_format: 16, extraction_version: 28, repository: if place == "other" { "other" } else { "repo" }.into(), commit: "commit".into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() };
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
    let identity = "3744dda7f330464fb5540252e29b251d7a21546fd38d4de8a29c46ad6359e84c";
    let dir = TempDir::new("finding-search-tiers");
    let state = dir.join("state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    registry.prepare_graph(&graph()).unwrap();
    registry.set_graph_state(1, StoreState::Published, Some(identity)).unwrap();
    registry.prepare_graph(&graph()).unwrap();
    registry.set_graph_state(2, StoreState::Published, Some("missing")).unwrap();
    let graphs = state.join("graphs");
    std::fs::create_dir_all(&graphs).unwrap();
    let fields = GraphIdentityFields { store_format: ::store::schema::STORE_SCHEMA_VERSION, extraction_version: 28, repository: "repo".into(), commit: "commit".into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() };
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
fn recovery_after_end_stale_jobs_discards_a_dead_jobs_graph() {
    for case in ["duplicate", "unpublished", "kept"] {
        let dir = TempDir::new(case);
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        let fields = GraphIdentityFields { store_format: ::store::schema::STORE_SCHEMA_VERSION, extraction_version: 28, repository: "repo".into(), commit: "commit".into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() };
        let identity = store::identity::graph_identity(&fields);
        if case == "duplicate" {
            assert_eq!(registry.prepare_graph(&graph()).unwrap().0, 1);
            let path = store::location::preparing_graph_file_path(&state, 1);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let store = Store::open_writer(&path).unwrap();
            store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields), 1).unwrap();
            drop(store);
            std::fs::rename(&path, store::location::graph_file_path(&state, &identity)).unwrap();
            registry.set_graph_state(1, StoreState::Published, Some(&identity)).unwrap();
        }
        let graph_id = registry.prepare_graph(&graph()).unwrap().0;
        if case == "duplicate" {
            assert_eq!(graph_id, 2);
            registry.set_graph_state(graph_id, StoreState::Publishing, Some(&identity)).unwrap();
        }
        let path = store::location::preparing_graph_file_path(&state, graph_id);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        let files = [path.clone(), path.with_extension("search.db"), path.with_extension("search-delta.db")];
        for file in &files { std::fs::write(file, b"preparing").unwrap(); }
        let target = JobTarget::Branch { repository: "repo".into(), branch: "main".into(), commit: "commit".into() };
        let dead = registry.queue_job(&target, &["dead-need".into()]).unwrap();
        registry.hold_graph(dead, graph_id).unwrap();
        let kept = if case == "kept" {
            let job = registry.queue_job(&target, &["kept-need".into()]).unwrap();
            registry.hold_graph(job, graph_id).unwrap();
            Some(job)
        } else { None };
        drop(registry);
        let registry = Registry::open(&state).unwrap();
        assert_eq!(registry.end_stale_jobs(&kept.into_iter().collect::<Vec<_>>()).unwrap(), 1, "{case}");
        let jobs = registry.read().unwrap().jobs;
        assert_eq!(jobs.iter().map(|job| job.job_id).collect::<Vec<_>>(), kept.into_iter().collect::<Vec<_>>(), "{case}");
        let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
        for table in ["registry_jobs", "registry_job_needs", "registry_job_graphs"] {
            let sql = format!("SELECT job_id FROM {table} ORDER BY job_id");
            let mut query = connection.prepare(&sql).unwrap();
            let ids = query.query_map([], |row| row.get::<_, i64>(0)).unwrap().collect::<Result<Vec<_>, _>>().unwrap();
            assert_eq!(ids, kept.into_iter().collect::<Vec<_>>(), "{case}: {table}");
        }
        if case != "kept" {
            if case == "duplicate" { registry.drop_publishing_duplicate(graph_id).unwrap(); }
            else { registry.discard_unpublished_graph(graph_id, None).unwrap(); }
            assert!(registry.read().unwrap().graphs.iter().all(|graph| graph.graph_id != graph_id), "{case}");
            for file in &files { assert!(!file.exists(), "{case}: {}", file.display()); }
        }
    }
}

#[test]
fn recovery_drops_a_publishing_duplicate_of_a_published_graph() {
    for case in ["duplicate", "published", "lone publishing", "held duplicate"] {
        let dir = TempDir::new(case);
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        let fields = GraphIdentityFields { store_format: ::store::schema::STORE_SCHEMA_VERSION, extraction_version: 28, repository: "repo".into(), commit: "commit".into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() };
        let identity = store::identity::graph_identity(&fields);
        let named = store::location::graph_file_path(&state, &identity);
        let named_search = named.with_extension("search.db");
        let named_tier = named.with_extension("search-delta.db");
        let lone = case == "lone publishing";
        for id in 1..=if lone { 1 } else { 2 } {
            assert_eq!(registry.prepare_graph(&graph()).unwrap().0, id, "{case}");
            let path = store::location::preparing_graph_file_path(&state, id);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            let store = Store::open_writer(&path).unwrap();
            store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields.clone()), 1).unwrap();
            drop(store);
            if id == 1 && !lone {
                std::fs::rename(&path, &named).unwrap();
                for file in [&named_search, &named_tier] { std::fs::write(file, b"published search").unwrap(); }
                registry.set_graph_state(id, StoreState::Published, Some(&identity)).unwrap();
                registry.set_branch_newest(&store::registry::BranchNewest { repository: "repo".into(), branch: "main".into(), parent: Some("parent".into()), scope_digest: "scope".into(), identity: identity.clone() }).unwrap();
            } else {
                for file in [path.with_extension("search.db"), path.with_extension("search-delta.db")] { std::fs::write(file, b"preparing search").unwrap(); }
                registry.set_graph_state(id, StoreState::Publishing, Some(&identity)).unwrap();
            }
        }
        let target = if lone { 1 } else { 2 };
        let prepared = store::location::preparing_graph_file_path(&state, target);
        let preparing_files = [prepared.clone(), prepared.with_extension("search.db"), prepared.with_extension("search-delta.db")];
        let preparing_bytes = preparing_files.iter().map(|file| std::fs::read(file).unwrap()).collect::<Vec<_>>();
        let named_files = [&named, &named_search, &named_tier];
        let named_bytes = if lone { vec![] } else { named_files.iter().map(|file| std::fs::read(file).unwrap()).collect::<Vec<_>>() };
        let held_job = if case == "held duplicate" {
            let job = registry.queue_job(&JobTarget::Branch { repository: "repo".into(), branch: "main".into(), commit: "commit".into() }, &[]).unwrap();
            registry.hold_graph(job, 2).unwrap();
            Some(job)
        } else { None };
        let before = registry.read().unwrap();
        if case == "duplicate" {
            assert_eq!(registry.recovery_findings().unwrap(), vec![RecoveryFinding::PublishingDuplicate { store: RegistryStore::Graph(2) }], "{case}");
            assert!(registry.drop_publishing_duplicate(2).is_ok(), "{case}");
            let after = registry.read().unwrap();
            assert_eq!(after.graphs.len(), 1, "{case}");
            assert_eq!(after.graphs[0], before.graphs[0], "{case}: published graph unchanged");
            assert_eq!(after.graphs[0].graph_id, 1, "{case}");
            assert_eq!(after.graphs[0].identity.as_deref(), Some(identity.as_str()), "{case}");
            assert_eq!(after.graphs[0].state, StoreState::Published, "{case}");
            assert_eq!(after.branches, before.branches, "{case}: newest pointer unchanged");
            assert!(registry.recovery_findings().unwrap().is_empty(), "{case}");
            for file in &preparing_files { assert!(!file.exists(), "{case}: {}", file.display()); }
            let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
            let branches: i64 = connection.query_row("SELECT COUNT(*) FROM registry_graph_branches WHERE graph_id = 2", [], |row| row.get(0)).unwrap();
            assert_eq!(branches, 0, "{case}: duplicate branches removed");
        } else {
            if lone {
                assert_eq!(registry.recovery_findings().unwrap(), vec![RecoveryFinding::PublishingUnfinished { store: RegistryStore::Graph(1) }], "{case}");
            }
            if let Some(job) = held_job {
                assert!(matches!(registry.drop_publishing_duplicate(2), Err(store::StoreError::HeldByJob { graph_id: 2, job_id }) if job_id == job), "{case}");
                let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
                let count: i64 = connection.query_row("SELECT COUNT(*) FROM registry_job_graphs WHERE job_id = ?1 AND graph_id = 2", [job], |row| row.get(0)).unwrap();
                assert_eq!(count, 1, "{case}: hold unchanged");
            } else {
                assert!(matches!(registry.drop_publishing_duplicate(1), Err(store::StoreError::NotInRegistry { .. })), "{case}");
            }
            assert_eq!(registry.read().unwrap(), before, "{case}: registry unchanged");
            for (file, bytes) in preparing_files.iter().zip(&preparing_bytes) { assert_eq!(&std::fs::read(file).unwrap(), bytes, "{case}: {}", file.display()); }
        }
        if !lone {
            for (file, bytes) in named_files.iter().zip(&named_bytes) { assert_eq!(&std::fs::read(file).unwrap(), bytes, "{case}: {}", file.display()); }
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
