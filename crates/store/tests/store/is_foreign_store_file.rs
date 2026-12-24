// codechi:test zit
use std::fs;

use rusqlite::Connection;
use store::location::is_foreign_store_file;

use crate::temp_dir::TempDir;

#[test]
fn is_foreign_store_file_cases() {
    for (label, expected) in [
        ("not-sqlite", true),
        ("sqlite-hot-journal", true),
        ("sqlite-wal", true),
        ("plain-sqlite-v0", true),
        ("plain-sqlite-v7", true),
        ("fake-header", true),
        ("keyless", true),
        ("short-key", true),
        ("empty", false),
        ("missing", false),
    ] {
        let dir = TempDir::new(label);
        let index = dir.join("idx");
        let db = index.join("ccting.db");
        fs::create_dir(&index).unwrap();
        match label {
            "not-sqlite" => {
                let mut bytes = b"SQLite format 3\0".to_vec();
                bytes.extend([0u8; 100]);
                fs::write(&db, bytes).unwrap();
            }
            "sqlite-hot-journal" | "sqlite-wal" => {
                store::Store::open_writer(&db).unwrap().close().unwrap();
                Connection::open(&db).unwrap().execute_batch("PRAGMA wal_checkpoint(TRUNCATE);").unwrap();
                for name in ["ccting.db-wal", "ccting.db-shm"] {
                    let path = index.join(name);
                    if path.exists() { fs::remove_file(path).unwrap(); }
                }
                if label == "sqlite-wal" { fs::write(index.join("ccting.db-wal"), b"side").unwrap(); }
            }
            "plain-sqlite-v0" | "plain-sqlite-v7" => {
                let connection = Connection::open(&db).unwrap();
                connection.execute_batch("CREATE TABLE t(x); INSERT INTO t VALUES (1);").unwrap();
                if label == "plain-sqlite-v7" { connection.execute_batch("PRAGMA user_version = 7;").unwrap(); }
                drop(connection);
            }
            "fake-header" => {
                let mut bytes = b"SQLite format 3\0".to_vec();
                bytes.extend([0x10, 0, 1, 1, 0, 64, 32, 32]);
                bytes.resize(4096, 0);
                fs::write(&db, bytes).unwrap();
            }
            "keyless" | "short-key" => {
                let bytes: Vec<u8> = (0..4096u32).map(|i| (i * 31 + 7) as u8).collect();
                fs::write(&db, bytes).unwrap();
                if label == "short-key" { fs::write(index.join("db.key"), b"key").unwrap(); }
            }
            "empty" => fs::write(&db, b"").unwrap(),
            _ => {}
        }
        if matches!(label, "not-sqlite" | "sqlite-hot-journal") {
            let mut journal = vec![0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];
            journal.extend([0u8; 504]);
            fs::write(index.join("ccting.db-journal"), journal).unwrap();
        }
        let snapshot = || {
            let mut files: Vec<_> = fs::read_dir(&index).unwrap().map(|entry| {
                let entry = entry.unwrap();
                (entry.file_name(), fs::read(entry.path()).unwrap())
            }).collect();
            files.sort_by(|a, b| a.0.cmp(&b.0));
            files
        };
        let before = snapshot();
        assert_eq!(is_foreign_store_file(&db), expected, "{label}: classification");
        assert_eq!(snapshot(), before, "{label}: directory names and file bytes");
    }
}

#[cfg(unix)]
#[test]
fn is_foreign_store_file_keeps_an_unreadable_store() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TempDir::new("unreadable");
    let index = dir.join("idx");
    let db = index.join("ccting.db");
    fs::create_dir(&index).unwrap();
    store::Store::open_writer(&db).unwrap().close().unwrap();
    Connection::open(&db).unwrap().execute_batch("PRAGMA wal_checkpoint(TRUNCATE);").unwrap();
    let bytes = fs::read(&db).unwrap();
    fs::set_permissions(&db, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::read(&db).is_ok() {
        fs::set_permissions(&db, fs::Permissions::from_mode(0o644)).unwrap();
        eprintln!("unreadable scenario skipped: this process reads mode 0000");
        return;
    }
    let foreign = is_foreign_store_file(&db);
    fs::set_permissions(&db, fs::Permissions::from_mode(0o644)).unwrap();
    assert!(foreign, "an undecidable store is kept");
    assert_eq!(fs::read(&db).unwrap(), bytes);
}

#[test]
fn is_foreign_store_file_keyed_and_directory() {
    use persistence_kit::{
        create_install_key, BackendConfiguration, EstateConfiguration, InstallKeyBackup, RowKey, SqliteStorage, Storage,
    };

    for (label, expected) in [("keyed-ting", false), ("wrong-key", true), ("directory", true)] {
        let dir = TempDir::new(label);
        let index = dir.join("idx");
        let db = index.join("ccting.db");
        fs::create_dir(&index).unwrap();
        if label == "directory" {
            fs::create_dir(&db).unwrap();
        } else {
            let backup = InstallKeyBackup::Directory(dir.join("backup"));
            create_install_key(&index, &backup).unwrap();
            let backend = BackendConfiguration::Sqlite { path: db.to_str().unwrap().to_string(), busy_timeout_secs: 1.0 };
            let config = EstateConfiguration::new(RowKey::nil(), backend).with_install_key_backup(backup);
            drop(SqliteStorage::new(config).unwrap().open(&store::schema::store_schema()).unwrap());
            assert_ne!(&fs::read(&db).unwrap()[..16], b"SQLite format 3\0", "fixture is encrypted");
            if label == "wrong-key" {
                fs::write(index.join("db.key"), [0x11u8; 32]).unwrap();
            }
        }
        let snapshot = || {
            let mut files: Vec<_> = fs::read_dir(&index).unwrap().map(|entry| {
                let entry = entry.unwrap();
                (entry.file_name(), fs::read(entry.path()).ok())
            }).collect();
            files.sort_by(|a, b| a.0.cmp(&b.0));
            files
        };
        let before = snapshot();
        let db_before = (label == "keyed-ting").then(|| fs::read(&db).unwrap());
        assert_eq!(is_foreign_store_file(&db), expected, "{label}: classification");
        let after = snapshot();
        if label == "keyed-ting" {
            assert_eq!(Some(fs::read(&db).unwrap()), db_before, "{label}: database bytes");
            for (name, _) in &before {
                assert!(after.iter().any(|(other, _)| other == name), "{label}: missing {name:?}");
            }
            for (name, _) in &after {
                assert!(before.iter().any(|(other, _)| other == name)
                    || name == "ccting.db-wal" || name == "ccting.db-shm", "{label}: unexpected {name:?}");
            }
        } else {
            assert_eq!(after, before, "{label}: directory names and file bytes");
        }
    }
}

#[test]
fn is_foreign_store_file_answers_tings_twice_and_an_empty_wal_is_no_guard() {
    let dir = TempDir::new("ting-twice");
    let index = dir.join("idx");
    let db = index.join("ccting.db");
    fs::create_dir(&index).unwrap();
    store::Store::open_writer(&db).unwrap().close().unwrap();
    assert!(!is_foreign_store_file(&db), "first call");
    assert!(!is_foreign_store_file(&db), "second call, after any side file the first admission left");
    fs::write(index.join("ccting.db-wal"), b"").unwrap();
    assert!(!is_foreign_store_file(&db), "an empty -wal holds no rows");
}
