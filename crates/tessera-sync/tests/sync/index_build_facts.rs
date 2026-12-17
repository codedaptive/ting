//! Build facts remain readable when a stored file record cannot be decoded.

use ::index_status::{read_index_build_facts, IndexBuildFacts, IndexState, INDEX_STATE_KEY};
use ::index_git::{INDEXED_WITH_EXTRACTION_VERSION_KEY, INDEXED_WITH_VERSION_KEY};
use ::shared_model::{FileRecord, Language};
use ::store_location::database_path;
use ::store_handle::Store;
use ::graph_data::StoreBatch;

use crate::support::temp_tree;

pub(crate) fn cases(cases: &mut crate::Cases) {
    cases.check("rit_build_facts_are_read_when_a_file_record_is_undecodable", move || {
        let tree = temp_tree("build-facts-undecodable");
        let db = database_path(&tree.root);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        let store = Store::open_writer(&db).unwrap();
        let files = [
            FileRecord {
                path: "src/a.rs".into(), content_hash: "hash-a".into(), language: Language::Rust,
                size: 1, modified_at: 0, indexed_at: 5_000, node_count: 0, errors: None, generated: None,
            },
            FileRecord {
                path: "src/b.rs".into(), content_hash: "hash-b".into(), language: Language::Rust,
                size: 1, modified_at: 0, indexed_at: 9_000, node_count: 0, errors: None, generated: None,
            },
        ];
        store.write_batch(&StoreBatch { files: &files, ..StoreBatch::default() }).unwrap();
        store.set_metadata(INDEX_STATE_KEY, "complete", 9_000).unwrap();
        store.set_metadata(INDEXED_WITH_VERSION_KEY, "0.1.0", 9_000).unwrap();
        store.set_metadata(INDEXED_WITH_EXTRACTION_VERSION_KEY, "1", 9_000).unwrap();
        let conn = rusqlite::Connection::open(database_path(&tree.root)).unwrap();
        conn.execute("UPDATE files SET content_hash = X'00' WHERE path = 'src/a.rs'", []).unwrap();

        assert!(store.all_files().is_err(), "the fixture must break a whole-record read");
        assert_eq!(store.last_indexed_at().unwrap(), Some(9_000));
        assert_eq!(
            read_index_build_facts(&store).unwrap(),
            IndexBuildFacts {
                state: Some(IndexState::Complete),
                built_with_version: Some("0.1.0".into()),
                built_with_extraction_version: Some(1),
                stale: true,
            }
        );
    });
}
