// codechi:test zit
use store::identity::{GraphIdentityFields, IdentityRecord, OwnGeneration, OwnGenerationInputs, RecordedIdentity};
use store::registry::Registry;
use store::{LayerOrigin, LayeredStore, StateRead, Store, StoreBatch};
use crate::{rows::node, seal::{read_fixture, write_fixture}, temp_dir::TempDir};

fn fields(commit: &str) -> GraphIdentityFields {
    GraphIdentityFields { store_format: 15, extraction_version: 28, repository: "repo".into(), commit: commit.into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() }
}

fn top_origin(read: StateRead<()>) -> Option<LayerOrigin> {
    let StateRead::Read { states, .. } = read else { panic!("unsettled") };
    states[0].origin.clone()
}

#[test]
fn snapshot_graph() {
    for case in ["writer", "sealed reader"] {
        let dir = TempDir::new("snapshot-graph");
        let prepared = dir.join("preparing.db");
        let source = dir.join("state/graphs/6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65.db");
        let source_search = dir.join("state/graphs/6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65.search.db");
        let copy = dir.join("copy/preparing.db");
        let copy_search = dir.join("copy/preparing.search.db");
        let store = Store::open_writer(&prepared).unwrap();
        let nodes = [node("id", "name", "a.rs", 1)];
        store.finish_index_job_recording(&StoreBatch { nodes: &nodes, ..Default::default() }, &[], &[], &IdentityRecord::Graph(fields("commit")), 1).unwrap();
        rusqlite::Connection::open(dir.join("preparing.search.db")).unwrap().execute("CREATE TABLE fixture (value INTEGER)", []).unwrap();
        if case == "sealed reader" {
            store.seal_graph_file(&source).unwrap();
            let registry = Registry::open_rebuilding(&dir.join("state"), 100).unwrap();
            let reader = Store::open_registered_graph_reader(&registry, "6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65").unwrap();
            reader.snapshot_graph(&copy).unwrap();
            assert!(reader.recorded_identity().unwrap().is_some(), "{case}");
            assert!(source_search.is_file(), "{case}");
        } else {
            assert!(dir.join("preparing.db-wal").is_file(), "{case}: committed WAL");
            store.snapshot_graph(&copy).unwrap();
            assert!(store.recorded_identity().unwrap().is_some(), "{case}");
        }
        assert!(copy_search.is_file(), "{case}");
        assert!(!std::fs::metadata(&copy).unwrap().permissions().readonly(), "{case}");
        let copied = Store::open_writer(&copy).unwrap();
        assert!(copied.node_by_id("id").unwrap().is_some(), "{case}");
        assert_eq!(copied.recorded_identity().unwrap(), None, "{case}");
        assert_eq!(top_origin(copied.read_one_state(|_| Ok(())).unwrap()), None, "{case}: origin before the copy's finish");
        copied.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields("other")), 2).unwrap();
        assert!(copied.recorded_identity().unwrap().is_some(), "{case}");
        assert_eq!(
            top_origin(copied.read_one_state(|_| Ok(())).unwrap()),
            None,
            "{case}: origin after the copy's finish"
        );
    }
    let dir = TempDir::new("snapshot-existing-search");
    let source = dir.join("source.db");
    let source_search = dir.join("source.search.db");
    let dest = dir.join("copy/preparing.db");
    let dest_search = dir.join("copy/preparing.search.db");
    std::fs::create_dir_all(dest.parent().unwrap()).unwrap();
    let store = Store::open_writer(&source).unwrap();
    write_fixture(&source_search, "source search");
    write_fixture(&dest_search, "existing search");
    let result = store.snapshot_graph(&dest);
    assert!(result.is_ok(), "existing search target: {result:?}");
    assert!(dest.is_file(), "existing search target: graph copied");
    assert_eq!(read_fixture(&dest_search), "source search", "existing search target: leftover replaced");
    assert_eq!(read_fixture(&source_search), "source search", "existing search target: source retained");
}

#[test]
fn snapshot_graph_carries_search_tiers() {
    let dir = TempDir::new("snapshot-graph-tiers");
    let tiers = [".search.db", ".search-delta.db", ".search-base-1.db"];
    let store = Store::open_writer(&dir.join("preparing.db")).unwrap();
    store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields("commit")), 1).unwrap();
    for tier in tiers {
        let source = dir.join(&format!("preparing{tier}"));
        write_fixture(&source, tier);
        let mut permissions = std::fs::metadata(&source).unwrap().permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(&source, permissions).unwrap();
    }
    store.snapshot_graph(&dir.join("copy/preparing.db")).unwrap();
    for tier in tiers {
        let copy = dir.join(&format!("copy/preparing{tier}"));
        assert_eq!(read_fixture(&copy), tier, "{tier}");
        assert!(!std::fs::metadata(&copy).unwrap().permissions().readonly(), "{tier}: writable");
    }
}

#[test]
fn snapshot_graph_cut_short_before_the_store_file() {
    let dir = TempDir::new("snapshot-graph-cut-short");
    let tiers = [".search.db", ".search-delta.db", ".search-base-2.db"];
    let store = Store::open_writer(&dir.join("preparing.db")).unwrap();
    store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields("commit")), 1).unwrap();
    for tier in tiers { write_fixture(&dir.join(&format!("preparing{tier}")), tier); }
    let blocked = dir.join("copy/preparing.search-delta.db");
    std::fs::create_dir_all(&blocked).unwrap();
    std::fs::write(blocked.join("blocker"), b"blocker").unwrap();
    let copy = dir.join("copy/preparing.db");

    assert!(store.snapshot_graph(&copy).is_err());
    assert!(!copy.exists());
    std::fs::remove_dir_all(&blocked).unwrap();
    assert!(store.snapshot_graph(&copy).is_ok());
    assert!(copy.is_file());
    for tier in tiers {
        assert_eq!(read_fixture(&dir.join(&format!("copy/preparing{tier}"))), tier, "{tier}");
    }
}

#[test]
fn snapshot_plain_index_carries_search_files() {
    let dir = TempDir::new("snapshot-plain-search");
    let index = dir.index();
    let files = ["ccting-search.db", "ccting-search-delta.db", "ccting-search-base-1.db"];
    let store = Store::open_writer(&index).unwrap();
    for file in files {
        write_fixture(&index.with_file_name(file), file);
    }
    store.snapshot_graph(&dir.join("copy/ccting.db")).unwrap();
    for file in files {
        let copy = dir.join("copy").join(file);
        assert!(copy.is_file(), "{file}");
        assert_eq!(read_fixture(&copy), file, "{file}");
    }
}

#[test]
fn snapshot_generation() {
    let dir = TempDir::new("snapshot-generation");
    let folder = dir.join("folder");
    let index = folder.join(".ccting");
    std::fs::create_dir_all(&index).unwrap();
    let first = index.join("ccting-own-1.db");
    let second = index.join("ccting-own-2.db");
    let own = |generation| IdentityRecord::Own { generation: OwnGeneration { folder: folder.to_str().unwrap().into(), index_folder: ".ccting".into(), generation }, inputs: OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None }, layers_below: vec![] };
    let base = Store::open_writer(&dir.index()).unwrap();
    let layer = LayeredStore::create(&first, Box::new(base)).unwrap();
    let nodes = [node("id", "name", "a.rs", 1)];
    layer.finish_index_job_recording(&StoreBatch { nodes: &nodes, ..Default::default() }, &[], &[], &own(1), 1).unwrap();
    assert_eq!(top_origin(layer.read_one_state(|_| Ok(())).unwrap()), Some(LayerOrigin::Own { generation: 1 }), "layer after its finish");
    layer.snapshot_graph(&second).unwrap();
    let base = Store::open_reader(&dir.index()).unwrap();
    let copy = LayeredStore::open(&second, Box::new(base)).unwrap().into_store();
    assert_eq!(copy.recorded_identity().unwrap(), Some(RecordedIdentity::Own {
        generation: OwnGeneration { folder: folder.to_str().unwrap().into(), index_folder: ".ccting".into(), generation: 2 },
        inputs: OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None },
    }));
    assert!(copy.node_by_id("id").unwrap().is_some());
    assert_eq!(top_origin(copy.read_one_state(|_| Ok(())).unwrap()), Some(LayerOrigin::Own { generation: 2 }), "copy at open");
    copy.finish_index_job_recording(&StoreBatch::default(), &[], &[], &own(2), 2).unwrap();
    assert!(copy.recorded_identity().unwrap().is_some());
}
