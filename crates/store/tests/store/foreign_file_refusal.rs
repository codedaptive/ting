// codechi:test zit
use std::path::Path;

use persistence_kit::{
    create_install_key, BackendConfiguration, EstateConfiguration, InstallKeyBackup, RowKey,
    SqliteStorage, Storage,
};
use store::location::{self, DbFileKind};
use store::registry::Registry;
use store::Store;

use crate::temp_dir::TempDir;

pub(crate) fn make_keyless_encrypted_file(path: &Path, backup_dir: &Path) {
    let directory = path.parent().unwrap();
    std::fs::create_dir_all(directory).unwrap();
    let backup = InstallKeyBackup::Directory(backup_dir.to_path_buf());
    create_install_key(directory, &backup).unwrap();
    let config = EstateConfiguration::new(
        RowKey::nil(),
        BackendConfiguration::Sqlite {
            path: path.to_str().unwrap().to_string(),
            busy_timeout_secs: 5.0,
        },
    )
    .with_install_key_backup(backup);
    let storage = SqliteStorage::new(config).unwrap();
    storage.open(&store::schema::store_schema()).unwrap();
    drop(storage);
    assert_ne!(&std::fs::read(path).unwrap()[..16], b"SQLite format 3\0");
    std::fs::remove_file(directory.join("db.key")).unwrap();
    std::fs::remove_dir_all(backup_dir).unwrap();
}

#[test]
fn keyless_index_probes_refuse_without_modification() {
    for case in ["encrypted", "garbage"] {
        let dir = TempDir::new("foreign-file-refusal");
        let root = dir.join("project");
        let path = location::database_path_in(&root, Some("idx"));
        if case == "encrypted" {
            make_keyless_encrypted_file(&path, &dir.join("backup"));
        } else {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, vec![b'x'; 4096]).unwrap();
        }
        let before = std::fs::read(&path).unwrap();
        assert!(location::has_foreign_db_file_in(&root, Some("idx")), "{case}");
        assert!(!location::is_initialized_in(&root, Some("idx")), "{case}");
        assert!(location::has_key_refused_db_file_in(&root, Some("idx")), "{case}");
        assert_eq!(location::classify_db_file(&path).unwrap(), DbFileKind::NotSqlite, "{case}");
        assert!(!Store::needs_rebuild(&path), "{case}");
        assert_eq!(std::fs::read(&path).unwrap(), before, "{case}");
        assert!(!root.join("idx/db.key").exists(), "{case}");
    }
}

#[test]
fn keyless_registry_is_rebuilt() {
    let dir = TempDir::new("keyless-registry");
    let state = dir.join("state");
    let path = location::registry_file_path(&state);
    make_keyless_encrypted_file(&path, &dir.join("backup"));
    let registry = Registry::open_rebuilding(&state, 1234).unwrap();
    let read = registry.read().unwrap();
    assert_eq!(read.rebuilt_at, Some(1234));
    assert!(read.graphs.is_empty());
    assert_eq!(&std::fs::read(&path).unwrap()[..16], b"SQLite format 3\0");
    assert!(!state.join("db.key").exists());
}
