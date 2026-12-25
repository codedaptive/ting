// codechi:test zit
use super::super::search_writer::SearchWriter;
use ::shared::test_support::TempDir;
use ::store::location::{search_index_file_path, DATABASE_FILENAME};
use persistence_kit::SqliteTempStore;

#[test]
fn zit_writer_connections_use_sidecar_settings() {
    let dir = TempDir::new("writer-sqlite-settings");
    let mut writer =
        SearchWriter::open(&search_index_file_path(&dir.join(DATABASE_FILENAME))).unwrap();
    let sidecar = writer.sidecar.clone();
    writer.handles().unwrap();
    let handles = writer.handles.as_mut().unwrap();
    let sidecar_storage = handles.storage.clone();
    let delta_storage = handles.open_delta(&sidecar).unwrap().storage.clone();
    for (name, storage) in [("sidecar", &sidecar_storage), ("delta", &delta_storage)] {
        assert_eq!(
            storage.configuration().sqlite_cache_size,
            Some(-64000),
            "{name} cache_size"
        );
        assert_eq!(
            storage.configuration().sqlite_temp_store,
            SqliteTempStore::Memory,
            "{name} temp_store"
        );
    }
}
