use std::path::PathBuf;

use index_search::discard_index;
use search_sink_fake::{RecordingSearchSink, SinkCall};
use shared::test_support::TempDir;
use ::store_location::{database_path, DATABASE_FILENAME};
use ::store_handle::Store;

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_the_index_and_its_sidecars_go_then_the_search_sidecar_is_told", move || {
        let db = database_path(&TempDir::new("discard-index"));
        let wal = PathBuf::from(format!("{}-wal", db.display()));
        let shm = PathBuf::from(format!("{}-shm", db.display()));
        let store = Store::open_writer(&db).unwrap();
        store.set_metadata("fixture", "v", 1).unwrap();
        assert!(db.exists() && wal.exists(), "an open index has its file and its WAL");
        store.close().unwrap();
        assert!(db.exists());
        let mut sink = RecordingSearchSink::default();
        assert_eq!(discard_index(&db, &mut sink, store_location::remove_database_files).unwrap(), None);
        assert!(!db.exists() && !wal.exists() && !shm.exists());
        assert_eq!(sink.calls, vec![SinkCall::Discard { db_path: db }]);
    });

    cases.check("rit_a_refused_discard_is_a_warning_and_the_index_is_still_gone", move || {
        let dir = TempDir::new("discard-index-refused");
        let db = dir.join(DATABASE_FILENAME);
        std::fs::write(&db, "x").unwrap();
        let mut sink = RecordingSearchSink { failing: true, ..RecordingSearchSink::default() };
        let warning = discard_index(&db, &mut sink, store_location::remove_database_files).unwrap().unwrap();
        assert!(warning.starts_with("search sidecar: discard failed"), "{warning}");
        assert!(!db.exists());
    });

    cases.check("rit_an_index_that_cannot_be_removed_is_an_error_and_the_sidecar_is_not_told", move || {
        let dir = TempDir::new("discard-index-error");
        let db = dir.join(DATABASE_FILENAME);
        std::fs::create_dir_all(db.join("inside")).unwrap();
        let mut sink = RecordingSearchSink::default();
        assert!(discard_index(&db, &mut sink, store_location::remove_database_files).is_err());
        assert!(sink.calls.is_empty());
    });
}
