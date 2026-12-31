// codechi:test zit
use std::path::Path;
use std::sync::Arc;
use store::identity::{graph_identity, GraphIdentityFields, IdentityRecord};
use store::location::{graph_file_path, preparing_graph_file_path};
use store::registry::Registry;
use store::{LayeredStore, Store, StoreBatch, StoreError};
use crate::temp_dir::TempDir;

pub(crate) fn write_fixture(path: &Path, value: &str) {
    let connection = rusqlite::Connection::open(path).unwrap();
    connection.execute("CREATE TABLE fixture (value TEXT)", []).unwrap();
    connection.execute("INSERT INTO fixture VALUES (?1)", [value]).unwrap();
}

pub(crate) fn read_fixture(path: &Path) -> String {
    let connection = rusqlite::Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    connection.query_row("SELECT value FROM fixture", [], |row| row.get(0)).unwrap()
}

#[test]
fn seal_graph_file() {
    for (overlay, search) in [(false, false), (false, true), (true, false), (true, true)] {
        let dir = TempDir::new("seal-graph");
        let state = dir.join("state");
        let prepared = state.join("graphs/preparing/1.db");
        let prepared_search = state.join("graphs/preparing/1.search.db");
        let registry = Registry::open_rebuilding(&state, 100).unwrap();
        let named = state.join("graphs/3744dda7f330464fb5540252e29b251d7a21546fd38d4de8a29c46ad6359e84c.db");
        let named_search = state.join("graphs/3744dda7f330464fb5540252e29b251d7a21546fd38d4de8a29c46ad6359e84c.search.db");
        std::fs::create_dir_all(prepared.parent().unwrap()).unwrap();
        if search { rusqlite::Connection::open(&prepared_search).unwrap().execute("CREATE TABLE fixture (value INTEGER)", []).unwrap(); }
        let record = IdentityRecord::Graph(GraphIdentityFields { store_format: 16, extraction_version: 28, repository: "repo".into(), commit: "commit".into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() });
        if overlay {
            let base = Store::open_writer(&dir.index()).unwrap();
            let layer = LayeredStore::create(&prepared, Box::new(base)).unwrap();
            layer.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
            layer.seal_graph_file(&named).unwrap();
            let base: Arc<dyn store::OverlayBase> = Arc::new(Store::open_reader(&dir.index()).unwrap());
            let reader = LayeredStore::open_registered_graph_reader(&registry, "3744dda7f330464fb5540252e29b251d7a21546fd38d4de8a29c46ad6359e84c", base).unwrap();
            assert!(reader.into_store().recorded_identity().unwrap().is_some(), "overlay {overlay} search {search}");
        } else {
            let store = Store::open_writer(&prepared).unwrap();
            store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
            store.seal_graph_file(&named).unwrap();
            let reader = Store::open_registered_graph_reader(&registry, "3744dda7f330464fb5540252e29b251d7a21546fd38d4de8a29c46ad6359e84c").unwrap();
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
        write_fixture(&prepared_search, "prepared search");
        for (path, present, value) in [(&named, has_named, "original store"), (&named_search, has_search, "original search")] {
            if present { write_fixture(path, value); }
        }
        let result = if overlay {
            let base = Store::open_writer(&dir.index()).unwrap();
            LayeredStore::create(&prepared, Box::new(base)).unwrap().seal_graph_file(&named)
        } else { Store::open_writer(&prepared).unwrap().seal_graph_file(&named) };
        if has_named {
            assert!(matches!(&result, Err(StoreError::LayerExists { path }) if *path == named), "{case}: {result:?}");
            assert!(prepared.is_file() && prepared_search.is_file(), "{case}: source files retained");
            assert_eq!(read_fixture(&prepared_search), "prepared search", "{case}: source search unchanged");
            for (path, present, value) in [(&named, has_named, "original store"), (&named_search, has_search, "original search")] {
                assert_eq!(path.exists(), present, "{case}: {}", path.display());
                if present { assert_eq!(read_fixture(path), value, "{case}: {}", path.display()); }
            }
        } else {
            assert!(result.is_ok(), "{case}: {result:?}");
            assert!(named.is_file() && !prepared.exists() && !prepared_search.exists(), "{case}: store and search moved");
            assert_eq!(read_fixture(&named_search), "prepared search", "{case}: leftover replaced");
        }
    }
}

#[test]
fn seal_graph_file_carries_search_tiers() {
    let dir = TempDir::new("seal-graph-tiers");
    let state = dir.join("state");
    let tiers = [".search.db", ".search-delta.db", ".search-base-2.db"];
    let graphs = [(1, "first"), (2, "second")].map(|(number, commit)| {
        let fields = GraphIdentityFields { store_format: ::store::schema::STORE_SCHEMA_VERSION, extraction_version: 28, repository: "repo".into(), commit: commit.into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() };
        let identity = graph_identity(&fields);
        let prepared = preparing_graph_file_path(&state, number);
        std::fs::create_dir_all(prepared.parent().unwrap()).unwrap();
        let store = Store::open_writer(&prepared).unwrap();
        store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields), 1).unwrap();
        for tier in tiers { write_fixture(&prepared.with_file_name(format!("{number}{tier}")), &format!("{commit}{tier}")); }
        store.seal_graph_file(&graph_file_path(&state, &identity)).unwrap();
        assert!(!prepared.exists(), "{commit}: prepared store");
        for tier in tiers { assert!(!prepared.with_file_name(format!("{number}{tier}")).exists(), "{commit}: prepared {tier}"); }
        (commit, identity)
    });
    for (commit, identity) in graphs {
        for tier in tiers {
            let published = state.join("graphs").join(format!("{identity}{tier}"));
            assert!(published.is_file(), "{commit}: {tier}");
            assert_eq!(read_fixture(&published), format!("{commit}{tier}"), "{commit}: {tier}");
            assert!(std::fs::metadata(&published).unwrap().permissions().readonly(), "{commit}: {tier}");
        }
    }
    for (case, number, stem, has_named) in [("leftover tier", 3, "c", false), ("named graph", 4, "d", true)] {
        let prepared = preparing_graph_file_path(&state, number);
        let named = graph_file_path(&state, &stem.repeat(64));
        let leftover = state.join("graphs").join(format!("{}.search-base-9.db", stem.repeat(64)));
        std::fs::write(&leftover, b"leftover").unwrap();
        if has_named { std::fs::write(&named, b"existing graph").unwrap(); }
        let store = Store::open_writer(&prepared).unwrap();
        for tier in tiers { write_fixture(&prepared.with_file_name(format!("{number}{tier}")), tier); }
        let result = store.seal_graph_file(&named);
        if has_named {
            assert!(matches!(&result, Err(StoreError::LayerExists { path }) if *path == named), "{case}: {result:?}");
            assert_eq!(std::fs::read(&named).unwrap(), b"existing graph", "{case}: graph unchanged");
            assert_eq!(std::fs::read(&leftover).unwrap(), b"leftover", "{case}: leftover unchanged");
            assert!(prepared.is_file(), "{case}: source retained");
            for tier in tiers { assert_eq!(read_fixture(&prepared.with_file_name(format!("{number}{tier}"))), tier, "{case}: source {tier}"); }
        } else {
            assert!(result.is_ok(), "{case}: {result:?}");
            assert!(named.is_file() && !prepared.exists() && !leftover.exists(), "{case}: graph moved and leftover removed");
            for tier in tiers {
                assert!(!prepared.with_file_name(format!("{number}{tier}")).exists(), "{case}: source {tier} removed");
                assert_eq!(read_fixture(&state.join("graphs").join(format!("{}{tier}", stem.repeat(64)))), tier, "{case}: moved {tier}");
            }
        }
    }
}

#[test]
fn seal_graph_file_cut_short_before_the_store_file() {
    let dir = TempDir::new("seal-graph-cut-short");
    let state = dir.join("state");
    let prepared = preparing_graph_file_path(&state, 1);
    std::fs::create_dir_all(prepared.parent().unwrap()).unwrap();
    let fields = GraphIdentityFields { store_format: ::store::schema::STORE_SCHEMA_VERSION, extraction_version: 28, repository: "repo".into(), commit: "commit".into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() };
    let identity = graph_identity(&fields);
    let named = graph_file_path(&state, &identity);
    let tiers = [".search.db", ".search-delta.db", ".search-base-2.db"];
    let store = Store::open_writer(&prepared).unwrap();
    store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields), 1).unwrap();
    for tier in tiers { write_fixture(&prepared.with_file_name(format!("1{tier}")), tier); }
    let blocked = state.join("graphs").join(format!("{identity}.search-delta.db"));
    std::fs::create_dir_all(&blocked).unwrap();
    std::fs::write(blocked.join("blocker"), b"blocker").unwrap();

    assert!(store.seal_graph_file(&named).is_err());
    assert!(!named.exists());
    assert!(prepared.is_file());
    std::fs::remove_dir_all(&blocked).unwrap();
    assert!(Store::open_writer(&prepared).unwrap().seal_graph_file(&named).is_ok());
    assert!(named.is_file());
    for tier in [".search.db", ".search-base-2.db"] {
        assert!(!state.join("graphs").join(format!("{identity}{tier}")).exists(), "{tier}");
    }
    assert_eq!(read_fixture(&blocked), ".search-delta.db");
}

#[cfg(unix)]
#[test]
fn seal_graph_file_leaves_owner_read_only() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TempDir::new("seal-graph-owner-read-only");
    let state = dir.join("state");
    let number = 1;
    let prepared = preparing_graph_file_path(&state, number);
    std::fs::create_dir_all(prepared.parent().unwrap()).unwrap();
    let fields = GraphIdentityFields { store_format: ::store::schema::STORE_SCHEMA_VERSION, extraction_version: 28, repository: "repo".into(), commit: "commit".into(), scope_digest: "scope".into(), parent: Some("parent".into()), outside_inputs_digest: "outside".into() };
    let identity = graph_identity(&fields);
    let named = graph_file_path(&state, &identity);
    let store = Store::open_writer(&prepared).unwrap();
    store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields), 1).unwrap();
    let tiers = [".search.db", ".search-delta.db", ".search-base-2.db"];
    for tier in tiers {
        write_fixture(&prepared.with_file_name(format!("{number}{tier}")), tier);
    }
    for path in std::iter::once(prepared.clone()).chain(tiers.map(|tier| prepared.with_file_name(format!("{number}{tier}")))) {
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
    }
    store.seal_graph_file(&named).unwrap();
    for path in std::iter::once(named).chain(tiers.map(|tier| state.join("graphs").join(format!("{identity}{tier}")))) {
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o400, "{}", path.display());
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
