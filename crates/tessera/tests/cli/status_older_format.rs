//! Status rejects an index recorded in an older store format.

use crate::cli_server::Server;
use crate::process_slot::process_slot;
use crate::repo::Repo;
use ::store::location::{classify_db_file, database_path, DbFileKind};
use ::store::schema::{STORE_KIT_ID, STORE_SCHEMA_VERSION};

#[test]
fn zit_status_on_an_older_format_index_names_both_formats_and_the_rebuild_command() {
    let _slot = process_slot(false);
    let fixture = Repo::new("status-older-format");
    let root = fixture.repo();
    {
        let server = Server::outside_root();
        let init = server.command(&root).env_remove("CCTING_DIR")
            .args(["init", "-y"]).arg(&root).output().unwrap();
        assert_eq!(init.status.code(), Some(0), "init: {}", String::from_utf8_lossy(&init.stderr));
    }

    let path = database_path(&root);
    assert_eq!(rusqlite::Connection::open(&path).unwrap().execute(
        "UPDATE \"_storagekit_migrations\" SET \"version\" = ?1 WHERE \"kit_id\" = ?2",
        rusqlite::params![STORE_SCHEMA_VERSION - 1, STORE_KIT_ID],
    ).unwrap(), 1);
    let server = Server::outside_root();
    let expected = format!(
        "index format {}, this ccting reads {}; run ccting index to rebuild",
        STORE_SCHEMA_VERSION - 1, STORE_SCHEMA_VERSION,
    );
    let rows: &[&[&str]] = &[&["status"], &["status", "-j"]];
    let failures: Vec<_> = rows.iter().filter_map(|args| {
        let output = server.command(&root).env_remove("CCTING_DIR").args(*args).output().unwrap();
        let stderr = String::from_utf8(output.stderr).unwrap();
        if output.status.code() == Some(1) && stderr.contains(&expected) {
            None
        } else {
            Some(format!("{args:?}: expected exit 1 and stderr containing {expected:?}; got {:?}, stderr {stderr:?}", output.status.code()))
        }
    }).collect();
    assert_eq!(classify_db_file(&path).unwrap(), DbFileKind::StoreVersion(STORE_SCHEMA_VERSION - 1));
    assert!(failures.is_empty(), "status format assertions:\n{}", failures.join("\n"));
}
