// codechi:test zit
use store::registry::{BranchNewest, BranchTip, JobTarget, OwnLayerKey, PreparingGraph, Publication, PublishOutcome, Registry, RegistryStore, StoreState};
use store::StoreError;
use crate::temp_dir::TempDir;

fn graph() -> PreparingGraph {
    PreparingGraph { repository: "repo".into(), branch: "main".into(), commit: "commit".into(), parent: None, scope_digest: "scope".into() }
}

fn key(folder: &str) -> OwnLayerKey {
    OwnLayerKey { folder: folder.into(), index_folder: ".ccting".into() }
}

#[test]
fn publish_graph() {
    for (case, tips, expected, newest) in [
        ("current", vec![("main", "commit")], PublishOutcome::Published, vec![("main", "new")]),
        ("moved", vec![("main", "other")], PublishOutcome::KeptWithoutPointer, vec![("main", "old")]),
        ("absent", vec![], PublishOutcome::KeptWithoutPointer, vec![("main", "old")]),
        ("two branches", vec![("main", "other"), ("next", "commit")], PublishOutcome::Published, vec![("main", "old"), ("next", "new")]),
    ] {
        let dir = TempDir::new(case);
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        registry.prepare_graph(&graph()).unwrap();
        if case == "two branches" { registry.add_graph_branch(1, "next").unwrap(); }
        registry.set_branch_newest(&BranchNewest { repository: "repo".into(), branch: "main".into(), parent: None, scope_digest: "scope".into(), identity: "old".into() }).unwrap();
        registry.set_graph_state(1, StoreState::Publishing, Some("new")).unwrap();
        assert_eq!(registry.read().unwrap().graphs[0].search_index_file, state.join("graphs/new.search.db"), "{case}");
        let branch_tips = tips.into_iter().map(|(branch, commit)| BranchTip { branch: branch.into(), commit: commit.into() }).collect();
        assert_eq!(registry.publish(&Publication::Graph { graph_id: 1, branch_tips }).unwrap(), expected, "{case}");
        let read = registry.read().unwrap();
        assert_eq!(read.graphs[0].state, StoreState::Published, "{case}");
        assert_eq!(read.branches.iter().map(|b| (b.branch.as_str(), b.identity.as_str())).collect::<Vec<_>>(), newest, "{case}");
    }
}

#[test]
fn zit_drop_unpublished_graph_removes_only_the_losing_row() {
    for case in ["publishing loser", "preparing", "published", "unknown"] {
        let dir = TempDir::new("drop-unpublished-graph");
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        let winner = registry.prepare_graph(&graph()).unwrap().0;
        registry.add_graph_branch(winner, "next").unwrap();
        registry.set_graph_state(winner, StoreState::Publishing, Some("identity")).unwrap();
        let file = store::location::graph_file_path(&state, "identity");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, b"winner graph").unwrap();
        assert_eq!(registry.publish(&Publication::Graph { graph_id: winner, branch_tips: vec![BranchTip { branch: "main".into(), commit: "commit".into() }] }).unwrap(), PublishOutcome::Published, "{case}");
        let loser = registry.prepare_graph(&graph()).unwrap().0;
        if case != "preparing" { registry.set_graph_state(loser, StoreState::Publishing, Some("identity")).unwrap(); }
        let before = registry.read().unwrap();
        let target = match case { "published" => winner, "unknown" => 999, _ => loser };
        let result = registry.drop_unpublished_graph(target);
        if case == "published" || case == "unknown" {
            assert!(matches!(result, Err(StoreError::NotInRegistry { .. })), "{case}: {result:?}");
            assert_eq!(registry.read().unwrap(), before, "{case}: registry unchanged");
        } else {
            assert!(result.is_ok(), "{case}: {result:?}");
            let after = registry.read().unwrap();
            assert_eq!(after.graphs, before.graphs.into_iter().filter(|g| g.graph_id != target).collect::<Vec<_>>(), "{case}: only target removed");
            assert_eq!(after.branches, before.branches, "{case}: newest unchanged");
            let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
            let count: i64 = connection.query_row("SELECT COUNT(*) FROM registry_graph_branches WHERE graph_id = ?1", [target], |row| row.get(0)).unwrap();
            assert_eq!(count, 0, "{case}: target branches removed");
        }
        let after = registry.read().unwrap();
        let published = after.graphs.iter().find(|g| g.graph_id == winner).unwrap();
        assert_eq!(published.state, StoreState::Published, "{case}: winner state");
        assert_eq!(published.branches, ["main", "next"], "{case}: winner branches");
        assert_eq!(after.branches, [BranchNewest { repository: "repo".into(), branch: "main".into(), parent: None, scope_digest: "scope".into(), identity: "identity".into() }], "{case}: newest pointer");
        assert_eq!(std::fs::read(&file).unwrap(), b"winner graph", "{case}: winner file");
    }
}

#[test]
fn zit_discard_unpublished_graph_removes_its_preparing_files_and_row() {
    for case in ["publishing loser", "preparing", "published", "unknown", "held by job", "held by other job", "held by own job", "needed by own job"] {
        let dir = TempDir::new("discard-unpublished-graph");
        let state = dir.join("state");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        let winner = registry.prepare_graph(&graph()).unwrap().0;
        registry.add_graph_branch(winner, "next").unwrap();
        registry.set_graph_state(winner, StoreState::Publishing, Some("identity")).unwrap();
        let named = store::location::graph_file_path(&state, "identity");
        std::fs::create_dir_all(named.parent().unwrap()).unwrap();
        let named_files = [named.clone(), named.with_extension("search.db"), named.with_extension("search-delta.db")];
        for path in &named_files { std::fs::write(path, b"winner file").unwrap(); }
        assert_eq!(registry.publish(&Publication::Graph { graph_id: winner, branch_tips: vec![BranchTip { branch: "main".into(), commit: "commit".into() }] }).unwrap(), PublishOutcome::Published, "{case}");
        let loser = registry.prepare_graph(&graph()).unwrap().0;
        registry.add_graph_branch(loser, "next").unwrap();
        if !["preparing", "held by other job", "held by own job"].contains(&case) { registry.set_graph_state(loser, StoreState::Publishing, Some("identity")).unwrap(); }
        let preparing = store::location::preparing_graph_file_path(&state, loser);
        std::fs::create_dir_all(preparing.parent().unwrap()).unwrap();
        let mut wal = preparing.as_os_str().to_os_string();
        wal.push("-wal");
        let mut shm = preparing.as_os_str().to_os_string();
        shm.push("-shm");
        let files = [preparing.clone(), wal.into(), shm.into(), preparing.with_extension("search.db"), preparing.with_extension("search-delta.db")];
        for path in &files { std::fs::write(path, b"preparing file").unwrap(); }
        let mut other_files = Vec::new();
        for id in [winner, 999] {
            let path = store::location::preparing_graph_file_path(&state, id);
            let mut wal = path.as_os_str().to_os_string();
            wal.push("-wal");
            let mut shm = path.as_os_str().to_os_string();
            shm.push("-shm");
            other_files.extend([path.clone(), wal.into(), shm.into(), path.with_extension("search.db"), path.with_extension("search-delta.db")]);
        }
        for path in &other_files { std::fs::write(path, b"other file").unwrap(); }
        let target = match case { "published" => winner, "unknown" => 999, _ => loser };
        let mut own_job = None;
        if ["held by job", "held by other job", "held by own job", "needed by own job"].contains(&case) {
            let needs = if ["held by job", "needed by own job"].contains(&case) { vec!["identity".into()] } else { vec![] };
            let job_id = registry.queue_job(&JobTarget::Branch { repository: "repo".into(), branch: "main".into(), commit: "commit".into() }, &needs).unwrap();
            if ["held by other job", "held by own job"].contains(&case) { registry.hold_graph(job_id, loser).unwrap(); }
            if ["held by own job", "needed by own job"].contains(&case) { own_job = Some(job_id); }
            if ["held by job", "held by other job"].contains(&case) {
                let other = if case == "held by other job" { Some(registry.queue_job(&JobTarget::Branch { repository: "repo".into(), branch: "other".into(), commit: "commit".into() }, &[]).unwrap()) } else { None };
                let before = registry.read().unwrap();
                for owner in [None, other] {
                    assert!(matches!(registry.discard_unpublished_graph(target, owner), Err(StoreError::HeldByJob { graph_id, job_id: held_job }) if graph_id == loser && held_job == job_id), "{case}: {owner:?}");
                    assert_eq!(registry.read().unwrap(), before, "{case}: registry unchanged");
                    for path in &files { assert_eq!(std::fs::read(path).unwrap(), b"preparing file", "{case}: {}", path.display()); }
                    if case == "held by other job" {
                        let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
                        let count: i64 = connection.query_row("SELECT COUNT(*) FROM registry_job_graphs WHERE job_id = ?1 AND graph_id = ?2", [job_id, loser], |row| row.get(0)).unwrap();
                        assert_eq!(count, 1, "{case}: hold unchanged");
                    }
                }
                registry.end_job(job_id).unwrap();
            }
        }
        let before = registry.read().unwrap();
        assert_eq!(before.graphs.iter().find(|g| g.graph_id == loser).unwrap().branches, ["main", "next"], "{case}: loser branches before");
        let result = registry.discard_unpublished_graph(target, own_job);
        if case == "published" || case == "unknown" {
            assert!(matches!(result, Err(StoreError::NotInRegistry { .. })), "{case}: {result:?}");
            assert_eq!(registry.read().unwrap(), before, "{case}: registry unchanged");
            for path in &files { assert_eq!(std::fs::read(path).unwrap(), b"preparing file", "{case}: {}", path.display()); }
        } else {
            assert!(result.is_ok(), "{case}: {result:?}");
            let after = registry.read().unwrap();
            assert_eq!(after.graphs, before.graphs.into_iter().filter(|g| g.graph_id != loser).collect::<Vec<_>>(), "{case}: only loser removed");
            assert_eq!(after.branches, before.branches, "{case}: newest unchanged");
            let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
            let count: i64 = connection.query_row("SELECT COUNT(*) FROM registry_graph_branches WHERE graph_id = ?1", [loser], |row| row.get(0)).unwrap();
            assert_eq!(count, 0, "{case}: loser branches removed");
            let holds: i64 = connection.query_row("SELECT COUNT(*) FROM registry_job_graphs WHERE graph_id = ?1", [loser], |row| row.get(0)).unwrap();
            assert_eq!(holds, 0, "{case}: loser holds removed");
            for path in &files { assert!(!path.exists(), "{case}: {}", path.display()); }
        }
        let after = registry.read().unwrap();
        let published = after.graphs.iter().find(|g| g.graph_id == winner).unwrap();
        assert_eq!(published.state, StoreState::Published, "{case}: winner state");
        assert_eq!(published.branches, ["main", "next"], "{case}: winner branches");
        assert_eq!(after.branches, [BranchNewest { repository: "repo".into(), branch: "main".into(), parent: None, scope_digest: "scope".into(), identity: "identity".into() }], "{case}: newest pointer");
        for path in &named_files { assert_eq!(std::fs::read(path).unwrap(), b"winner file", "{case}: {}", path.display()); }
        for path in &other_files { assert_eq!(std::fs::read(path).unwrap(), b"other file", "{case}: {}", path.display()); }
    }
}

#[test]
fn zit_discard_unpublished_graph_drops_rows_before_files() {
    let dir = TempDir::new("discard-unpublished-graph-removal-fails");
    let state = dir.join("state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    let loser = registry.prepare_graph(&graph()).unwrap().0;
    registry.add_graph_branch(loser, "next").unwrap();
    assert_eq!(registry.read().unwrap().graphs[0].branches, ["main", "next"]);
    let preparing = store::location::preparing_graph_file_path(&state, loser);
    std::fs::create_dir_all(&preparing).unwrap();
    std::fs::write(preparing.join("occupied"), b"file").unwrap();

    assert!(matches!(registry.discard_unpublished_graph(loser, None), Err(StoreError::Unreadable { path, .. }) if path == preparing));
    assert!(!registry.read().unwrap().graphs.iter().any(|graph| graph.graph_id == loser));
    let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
    let count: i64 = connection.query_row("SELECT COUNT(*) FROM registry_graph_branches WHERE graph_id = ?1", [loser], |row| row.get(0)).unwrap();
    assert_eq!(count, 0);
    assert!(preparing.is_dir());
}

#[test]
fn publish_generation() {
    for (case, chain, outcome) in [("same", vec!["near".into(), "far".into()], PublishOutcome::Published), ("moved", vec!["far".into(), "near".into()], PublishOutcome::Discarded)] {
        let dir = TempDir::new(case);
        let folder = dir.join("folder");
        std::fs::create_dir_all(folder.join(".ccting")).unwrap();
        let key = key(folder.to_str().unwrap());
        let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
        registry.prepare_own_generation(&key, &[]).unwrap();
        registry.set_current_generation(&key, Some(1)).unwrap();
        registry.prepare_own_generation(&key, &["near".into(), "far".into()]).unwrap();
        registry.set_generation_state(&key, 2, StoreState::Publishing).unwrap();
        let file = folder.join(".ccting/ccting-own-2.db");
        let search = folder.join(".ccting/ccting-own-2.search.db");
        for path in [&file, &search] { rusqlite::Connection::open(path).unwrap().execute("CREATE TABLE fixture (value INTEGER)", []).unwrap(); }
        assert_eq!(registry.read().unwrap().own_layers[0].generations[1].search_index_file, search, "{case}");
        let connection = rusqlite::Connection::open(dir.join("state/ccting-graphs.db")).unwrap();
        let pin_count = || connection.query_row("SELECT COUNT(*) FROM registry_generation_pins WHERE folder = ?1 AND index_folder = ?2 AND generation = 2", [&key.folder, &key.index_folder], |row| row.get::<_, i64>(0)).unwrap();
        assert_eq!(pin_count(), 2, "{case}: prepared pins");
        assert_eq!(registry.publish(&Publication::Generation { key: key.clone(), generation: 2, chain }).unwrap(), outcome, "{case}");
        let read = registry.read().unwrap();
        let layer = &read.own_layers[0];
        if case == "same" {
            assert_eq!(layer.current_generation, Some(2), "{case}");
            assert_eq!(layer.generations[1].state, StoreState::Published, "{case}");
            assert_eq!(layer.generations[1].pins, ["near", "far"], "{case}");
        } else {
            assert_eq!(layer.current_generation, Some(1), "{case}");
            assert_eq!(layer.generations.len(), 1, "{case}");
            assert_eq!(pin_count(), 0, "{case}: discarded generation pins");
            assert!(!file.exists() && !search.exists(), "{case}");
        }
    }
}

#[test]
fn publish_refuses_non_publishing() {
    let dir = TempDir::new("publish-refused");
    let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
    registry.prepare_graph(&graph()).unwrap();
    registry.prepare_own_generation(&key("/a"), &[]).unwrap();
    let before = registry.read().unwrap();
    for (case, publication, expected) in [
        ("preparing graph", Publication::Graph { graph_id: 1, branch_tips: vec![] }, "publishing graph 1"),
        ("unknown graph", Publication::Graph { graph_id: 7, branch_tips: vec![] }, "publishing graph 7"),
        ("preparing generation", Publication::Generation { key: key("/a"), generation: 1, chain: vec![] }, "publishing generation /a/.ccting#1"),
        ("unknown generation", Publication::Generation { key: key("/a"), generation: 7, chain: vec![] }, "publishing generation /a/.ccting#7"),
        ("unknown layer", Publication::Generation { key: key("/missing"), generation: 1, chain: vec![] }, "publishing generation /missing/.ccting#1"),
    ] {
        assert!(matches!(registry.publish(&publication), Err(StoreError::NotInRegistry { what }) if what == expected), "{case}");
        assert_eq!(registry.read().unwrap(), before, "{case}");
    }
}

#[test]
fn discard_store() {
    let dir = TempDir::new("discard");
    let state = dir.join("state");
    let registry = Registry::open_rebuilding(&state, 100).unwrap();
    registry.prepare_graph(&graph()).unwrap();
    registry.set_graph_state(1, StoreState::Published, Some("identity")).unwrap();
    registry.set_branch_newest(&BranchNewest { repository: "repo".into(), branch: "main".into(), parent: None, scope_digest: "scope".into(), identity: "identity".into() }).unwrap();
    let paths = [
        state.join("graphs/identity.db"),
        state.join("graphs/identity.search.db"),
        state.join("graphs/identity.search-delta.db"),
        state.join("graphs/identity.search-base-1.db"),
        state.join("graphs/preparing/1.db"),
        state.join("graphs/preparing/1.search.db"),
        state.join("graphs/preparing/1.search-delta.db"),
    ];
    for path in &paths { std::fs::create_dir_all(path.parent().unwrap()).unwrap(); rusqlite::Connection::open(path).unwrap().execute("CREATE TABLE fixture (value INTEGER)", []).unwrap(); }
    let connection = rusqlite::Connection::open(state.join("ccting-graphs.db")).unwrap();
    let count = |table: &str| connection.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |row| row.get::<_, i64>(0)).unwrap();
    assert_eq!(count("registry_graph_branches"), 1, "graph branches before");
    assert_eq!(count("registry_branch_newest"), 1, "newest before");
    registry.discard_store(&RegistryStore::Graph(1)).unwrap();
    assert_eq!(count("registry_graph_branches"), 0, "graph branches removed");
    assert_eq!(count("registry_branch_newest"), 0, "newest removed");
    assert!(paths.iter().all(|p| !p.exists()), "graph files");
    let read = registry.read().unwrap();
    assert!(read.graphs.is_empty() && read.branches.is_empty(), "graph and newest removed");
    let folder = dir.join("folder");
    std::fs::create_dir_all(folder.join(".ccting")).unwrap();
    let key = key(folder.to_str().unwrap());
    registry.prepare_own_generation(&key, &["pin".into()]).unwrap();
    registry.set_current_generation(&key, Some(1)).unwrap();
    let file = folder.join(".ccting/ccting-own-1.db");
    let search = folder.join(".ccting/ccting-own-1.search.db");
    let delta = folder.join(".ccting/ccting-own-1.search-delta.db");
    for path in [&file, &search, &delta] {
        rusqlite::Connection::open(path).unwrap().execute("CREATE TABLE fixture (value INTEGER)", []).unwrap();
    }
    assert_eq!(count("registry_generation_pins"), 1, "generation pins before");
    registry.discard_store(&RegistryStore::Generation { key: key.clone(), generation: 1 }).unwrap();
    assert_eq!(count("registry_generation_pins"), 0, "generation pins removed");
    let read = registry.read().unwrap();
    assert_eq!(read.own_layers[0].current_generation, None, "current cleared");
    assert!(read.own_layers[0].generations.is_empty() && !file.exists() && !search.exists(), "generation removed");
    assert!(!delta.exists(), "generation search delta removed");
    for (case, store, expected) in [("graph", RegistryStore::Graph(7), "graph 7".to_string()), ("generation", RegistryStore::Generation { key: key.clone(), generation: 7 }, format!("generation {}/.ccting#7", folder.display()))] {
        assert!(matches!(registry.discard_store(&store), Err(StoreError::NotInRegistry { what }) if what == expected), "{case}");
        assert_eq!(registry.read().unwrap(), read, "{case}");
    }
}
