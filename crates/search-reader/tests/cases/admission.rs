use crate::*;
use persistence_kit::{SchemaDeclaration, Storage};
use search_sidecar::{search_sidecar_path, sidecar_storage, SEARCH_KIT_ID};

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
    let mut writer = SearchWriter::open(&dir.join(DATABASE_FILENAME)).unwrap();
    writer.begin().unwrap();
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
fn a_zero_length_sidecar_beside_a_wal_is_an_error_and_its_wal_is_kept() {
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
    let sidecar = search_sidecar_path(&db);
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
