// codechi:test rit
use persistence_kit::{SchemaDeclaration, Storage};

use super::search_reader::SearchReader;
use ::shared::test_support::TempDir;
use ::store::location::DATABASE_FILENAME;
use crate::search::corpus::corpus_test_support::node;
use crate::search::corpus::search_kit_id::SEARCH_KIT_ID;
use crate::search::corpus::sidecar_storage::sidecar_storage;
use crate::search::corpus::SearchWriter;

#[test]
fn a_missing_sidecar_is_no_sidecar_and_is_not_created() {
    let dir = TempDir::new("reader-open-missing");
    assert!(SearchReader::open(&dir.join(DATABASE_FILENAME))
        .unwrap()
        .is_none());
    assert!(!dir.join("ccting-search.db").exists());
}

#[test]
fn a_sidecar_with_no_corpus_yet_is_no_sidecar() {
    let dir = TempDir::new("reader-open-empty");
    let _writer = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    assert!(SearchReader::open(&dir.join(DATABASE_FILENAME))
        .unwrap()
        .is_none());
}

#[test]
fn a_sidecar_of_another_version_is_no_sidecar() {
    let dir = TempDir::new("reader-open-version");
    let storage = sidecar_storage(&dir.join("ccting-search.db"), 1.0).unwrap();
    storage
        .open(&SchemaDeclaration::new(SEARCH_KIT_ID, 99, vec![]))
        .unwrap();
    drop(storage);
    assert!(SearchReader::open(&dir.join(DATABASE_FILENAME))
        .unwrap()
        .is_none());
}

#[test]
fn a_graph_store_opens_its_named_search_file() {
    let dir = TempDir::new("reader-open-graph");
    let graphs = dir.join("graphs");
    std::fs::create_dir_all(&graphs).unwrap();
    let db = graphs.join("aaaa.db");
    let mut writer = SearchWriter::open(&db).unwrap();
    writer.rebuild(&[node("n1", "alpha", "a.ts")]).unwrap();
    assert!(graphs.join("aaaa.search.db").is_file());
    let mut reader = SearchReader::open(&db).unwrap().unwrap();
    assert_eq!(reader.phrase_matches(&["alpha".into()], false).unwrap().ids, ["n1"]);
}

#[test]
fn a_rebuilt_sidecar_opens_at_its_generations() {
    let dir = TempDir::new("reader-open");
    let mut writer = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    writer.rebuild(&[node("n1", "x", "a.ts")]).unwrap();
    let reader = SearchReader::open(&dir.join(DATABASE_FILENAME))
        .unwrap()
        .unwrap();
    let view = reader.view.as_ref().unwrap();
    assert_eq!(
        (view.meta.base_generation, view.meta.delta_generation),
        (1, 1)
    );
    assert!(view.base.is_some() && view.delta.is_none());
}

mod integration {
    use super::*;

    #[test]
    fn zit_a_zero_length_sidecar_beside_a_wal_is_an_error_and_its_wal_is_kept() {
        let scratch = TempDir::new("reader-open-wal-source");
        let connection = rusqlite::Connection::open(scratch.join("source.db")).unwrap();
        connection
            .execute_batch(
                "PRAGMA journal_mode=WAL; PRAGMA wal_autocheckpoint=0; \
                 CREATE TABLE sample (value INTEGER); INSERT INTO sample VALUES (1);",
            )
            .unwrap();
        let wal_bytes = std::fs::read(scratch.join("source.db-wal")).unwrap();

        let dir = TempDir::new("reader-open-wal");
        let db = dir.join(DATABASE_FILENAME);
        let sidecar = dir.join("ccting-search.db");
        let wal = dir.join("ccting-search.db-wal");
        std::fs::write(&sidecar, []).unwrap();
        std::fs::write(&wal, &wal_bytes).unwrap();

        let result = SearchReader::open(&db);
        assert!(
            result.is_err(),
            "SearchReader::open error: {:?}",
            result.as_ref().err()
        );
        assert_eq!(std::fs::read(&wal).unwrap(), wal_bytes);
        assert_eq!(std::fs::metadata(&sidecar).unwrap().len(), 0);
    }
}
