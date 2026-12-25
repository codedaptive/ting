// codechi:test zit
#![cfg(unix)]

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

use persistence_kit::{
    apply_install_encryption_to_conn_with_backup, create_install_key, sqlite_open_v2,
    BackendConfiguration, EstateConfiguration, InstallKeyBackup, RowKey, SqliteStorage, Storage,
};
use rusqlite::OpenFlags;
use store::{Store, StoreError};

use crate::temp_dir::TempDir;

#[test]
fn restored_key_cleanup() {
    if let Some(path) = std::env::var_os("CCTING_RESTORED_KEY_CHILD") {
        let label = std::env::var("CCTING_RESTORED_KEY_CASE").unwrap();
        let path = Path::new(&path);
        let result = if label == "busy" {
            Store::open_writer_with_busy_timeout(path, Duration::from_millis(100))
        } else {
            Store::open_writer(path)
        };
        let error = match result {
            Ok(_) => panic!("{label}: open unexpectedly succeeded"),
            Err(error) => error,
        };
        match label.as_str() {
            "unreadable-key" => assert!(!path.parent().unwrap().join("db.key").exists(), "{label}"),
            "busy" => assert!(error.is_busy(), "{label}: {error:?}"),
            "version" => assert!(matches!(error, StoreError::SchemaVersion { found, expected }
                if found == store::schema::STORE_SCHEMA_VERSION + 1 && expected == store::schema::STORE_SCHEMA_VERSION), "{label}"),
            _ => unreachable!(),
        }
        return;
    }

    for label in ["unreadable-key", "busy", "version"] {
        let dir = TempDir::new(label);
        let home = dir.join("home");
        let index = dir.join("index");
        let path = index.join("ccting.db");
        let key = index.join("db.key");
        fs::create_dir(&home).unwrap();
        fs::create_dir(&index).unwrap();
        let backup = InstallKeyBackup::Directory(home.join(".mootx01-key-backup"));
        create_install_key(&index, &backup).unwrap();
        let original_key = fs::read(&key).unwrap();
        if label == "unreadable-key" {
            fs::write(&path, vec![b'x'; 4096]).unwrap();
        } else {
            let config = EstateConfiguration::new(
                RowKey::nil(),
                BackendConfiguration::Sqlite {
                    path: path.to_str().unwrap().to_string(),
                    busy_timeout_secs: 1.0,
                },
            ).with_install_key_backup(backup.clone());
            let storage = SqliteStorage::new(config).unwrap();
            let mut schema = store::schema::store_schema();
            if label == "version" {
                schema.version = store::schema::STORE_SCHEMA_VERSION + 1;
            }
            storage.open(&schema).unwrap();
            storage.close().unwrap();
        }
        let lock = if label == "busy" {
            let connection = sqlite_open_v2(&path, OpenFlags::default()).unwrap().unwrap();
            apply_install_encryption_to_conn_with_backup(&connection, path.to_str().unwrap(), &backup).unwrap();
            connection.execute_batch("PRAGMA locking_mode=EXCLUSIVE; BEGIN EXCLUSIVE;").unwrap();
            Some(connection)
        } else {
            None
        };
        fs::remove_file(&key).unwrap();
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "restored_key_cleanup::restored_key_cleanup", "--nocapture"])
            .env("HOME", &home)
            .env("CCTING_RESTORED_KEY_CHILD", &path)
            .env("CCTING_RESTORED_KEY_CASE", label)
            .output().unwrap();
        assert!(output.status.success(), "{label}: stdout: {}; stderr: {}",
            String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{label}: child test did not run");
        if label == "unreadable-key" {
            assert!(!key.exists(), "{label}");
            assert_eq!(fs::read(&path).unwrap(), vec![b'x'; 4096], "{label}");
        } else {
            assert_eq!(fs::read(&key).unwrap(), original_key, "{label}: restored key was not kept");
        }
        drop(lock);
    }
}
