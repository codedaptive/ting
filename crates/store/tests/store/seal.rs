// codechi:test zit
use std::sync::Arc;
use store::identity::{GraphIdentityFields, IdentityRecord};
use store::{LayeredStore, Store, StoreBatch, StoreError};
use crate::temp_dir::TempDir;

#[test]
fn seal_graph_file() {
    for (overlay, search) in [(false, false), (false, true), (true, false), (true, true)] {
        let dir = TempDir::new("seal-graph");
        let state = dir.join("state");
        let prepared = state.join("graphs/preparing/1.db");
        let prepared_search = state.join("graphs/preparing/1.search.db");
        let named = state.join("graphs/6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65.db");
        let named_search = state.join("graphs/6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65.search.db");
        std::fs::create_dir_all(prepared.parent().unwrap()).unwrap();
        if search { rusqlite::Connection::open(&prepared_search).unwrap().execute("CREATE TABLE fixture (value INTEGER)", []).unwrap(); }
        let record = IdentityRecord::Graph(GraphIdentityFields { store_format: 15, extraction_version: 28, repository: "repo".into(), commit: "commit".into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() });
        if overlay {
            let base = Store::open_writer(&dir.index()).unwrap();
            let layer = LayeredStore::create(&prepared, Box::new(base)).unwrap();
            layer.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
            layer.seal_graph_file(&named).unwrap();
            let base: Arc<dyn store::OverlayBase> = Arc::new(Store::open_reader(&dir.index()).unwrap());
            let reader = LayeredStore::open_graph_reader(&state, "6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65", "main", base).unwrap();
            assert!(reader.into_store().recorded_identity().unwrap().is_some(), "overlay {overlay} search {search}");
        } else {
            let store = Store::open_writer(&prepared).unwrap();
            store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
            store.seal_graph_file(&named).unwrap();
            let reader = Store::open_graph_reader(&state, "6fe25fe42dd4acc40bed100b47db7db7628b090e0fba7264e9af017472f7ff65", "main").unwrap();
            assert!(reader.recorded_identity().unwrap().is_some(), "overlay {overlay} search {search}");
            assert!(matches!(reader.seal_graph_file(&state.join("other.db")), Err(StoreError::ReadOnly)), "reader");
        }
        assert!(!prepared.exists() && !prepared_search.exists(), "overlay {overlay} search {search}");
        for suffix in ["-wal", "-shm"] { assert!(!std::path::PathBuf::from(format!("{}{suffix}", prepared.display())).exists(), "overlay {overlay} search {search} sidecar {suffix}"); }
        assert!(named.is_file() && std::fs::metadata(&named).unwrap().permissions().readonly(), "overlay {overlay} search {search}");
        assert_eq!(named_search.exists(), search, "overlay {overlay} search {search}");
        if search { assert!(std::fs::metadata(&named_search).unwrap().permissions().readonly(), "overlay {overlay} search {search}"); }
    }
    for (case, overlay, has_named, has_search) in [
        ("plain named", false, true, false), ("plain search", false, false, true), ("plain both", false, true, true),
        ("overlay named", true, true, false), ("overlay search", true, false, true), ("overlay both", true, true, true),
    ] {
        let dir = TempDir::new("seal-existing");
        let prepared = dir.join("preparing/1.db");
        let prepared_search = dir.join("preparing/1.search.db");
        let named = dir.join("graphs/named.db");
        let named_search = dir.join("graphs/named.search.db");
        std::fs::create_dir_all(prepared.parent().unwrap()).unwrap();
        std::fs::create_dir_all(named.parent().unwrap()).unwrap();
        rusqlite::Connection::open(&prepared_search).unwrap().execute("CREATE TABLE fixture (value INTEGER)", []).unwrap();
        for (path, present, value) in [(&named, has_named, "original store"), (&named_search, has_search, "original search")] {
            if present {
                let connection = rusqlite::Connection::open(path).unwrap();
                connection.execute("CREATE TABLE fixture (value TEXT)", []).unwrap();
                connection.execute("INSERT INTO fixture VALUES (?1)", [value]).unwrap();
            }
        }
        let result = if overlay {
            let base = Store::open_writer(&dir.index()).unwrap();
            LayeredStore::create(&prepared, Box::new(base)).unwrap().seal_graph_file(&named)
        } else { Store::open_writer(&prepared).unwrap().seal_graph_file(&named) };
        assert!(matches!(&result, Err(StoreError::LayerExists { .. })), "{case}: {result:?}");
        assert!(prepared.is_file() && prepared_search.is_file(), "{case}: source files retained");
        for (path, present, value) in [(&named, has_named, "original store"), (&named_search, has_search, "original search")] {
            assert_eq!(path.exists(), present, "{case}: {}", path.display());
            if present {
                let stored: String = rusqlite::Connection::open(path).unwrap().query_row("SELECT value FROM fixture", [], |row| row.get(0)).unwrap();
                assert_eq!(stored, value, "{case}: {}", path.display());
            }
        }
    }
}

#[test]
fn seal_generation_file() {
    let dir = TempDir::new("seal-generation");
    let path = dir.join("own.db");
    let base = Store::open_writer(&dir.index()).unwrap();
    let layer = LayeredStore::create(&path, Box::new(base)).unwrap();
    layer.begin_index_job(1).unwrap();
    layer.seal_generation_file().unwrap();
    assert!(path.is_file() && !std::fs::metadata(&path).unwrap().permissions().readonly());
    let wal = dir.join("own.db-wal");
    assert!(std::fs::metadata(wal).map(|m| m.len() == 0).unwrap_or(true));
    layer.begin_index_job(2).unwrap();
}
