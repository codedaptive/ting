// codechi:test zit
use std::fs;

use host_lock::writer::REBUILD_LOCK_FILE;
use repo_state::git::temp_dir;
use store::location::database_path_in;
use store::schema::{STORE_KIT_ID, STORE_SCHEMA_VERSION};
use store::Store;

use super::is_finished_index;
use crate::folder::lock_path_in;

#[test]
fn only_complete_current_indexes_without_a_rebuild_qualify() {
    let folder = Some(".source");
    for (case, expected) in [
        ("complete", true),
        ("missing", false),
        ("rebuilding", false),
        ("older", false),
        ("incomplete", false),
    ] {
        let root = temp_dir(case);
        let db = database_path_in(&root, folder);
        if case != "missing" {
            let store = Store::open_writer(&db).unwrap();
            store.finish_index_job(&Default::default(), &[("fixture", "value")], 1).unwrap();
            if case == "incomplete" {
                store.begin_index_job(2).unwrap();
            }
        }
        if case == "rebuilding" {
            fs::write(lock_path_in(&root, folder, REBUILD_LOCK_FILE), b"1").unwrap();
        }
        if case == "older" {
            let db_conn = rusqlite::Connection::open(&db).unwrap();
            assert_eq!(db_conn.execute(
                "UPDATE _storagekit_migrations SET version = ?1 WHERE kit_id = ?2",
                rusqlite::params![STORE_SCHEMA_VERSION - 1, STORE_KIT_ID],
            ).unwrap(), 1);
        }
        let before = (case == "older").then(|| fs::read(&db).unwrap());
        assert_eq!(is_finished_index(&root, folder), expected, "{case}");
        if let Some(bytes) = before {
            assert_eq!(fs::read(&db).unwrap(), bytes, "{case}");
        }
    }
}
