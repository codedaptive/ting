// codechi:test zit
use std::fs;

use sha2::{Digest, Sha256};
use store::{location, Store};

use crate::temp_dir::TempDir;

#[test]
fn is_foreign_store_file() {
    let cases = [
        ("garbage", true),
        ("ting", false),
        ("journal", true),
        ("wal", true),
        ("empty-wal", false),
        ("sqlite-0", true),
        ("sqlite-7", true),
        ("keyless", true),
        ("empty", false),
        ("missing", false),
        ("directory", true),
        #[cfg(unix)]
        ("symlink", false),
    ];
    for (label, expected) in cases {
        let dir = TempDir::new(label);
        let index = dir.join("index");
        fs::create_dir(&index).unwrap();
        let path = index.join("ccting.db");
        match label {
            "garbage" => {
                fs::write(&path, vec![b'x'; 4096]).unwrap();
                fs::write(index.join("db.key"), [b'k'; 32]).unwrap();
            }
            "ting" | "journal" | "wal" | "empty-wal" => {
                drop(Store::open_writer(&path).unwrap());
                assert!(!index.join("db.key").exists(), "{label}");
                assert!(!index.join("ccting.db-journal").exists(), "{label}");
                assert!(!index.join("ccting.db-wal").exists(), "{label}");
                if label == "journal" {
                    let mut journal = vec![0; 512];
                    journal[..8].copy_from_slice(&[0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7]);
                    fs::write(index.join("ccting.db-journal"), journal).unwrap();
                } else if label == "wal" {
                    fs::write(index.join("ccting.db-wal"), b"wal bytes").unwrap();
                } else if label == "empty-wal" {
                    fs::write(index.join("ccting.db-wal"), b"").unwrap();
                }
            }
            "sqlite-0" | "sqlite-7" => {
                let connection = rusqlite::Connection::open(&path).unwrap();
                connection.execute_batch(if label == "sqlite-7" {
                    "CREATE TABLE t(x); PRAGMA user_version = 7;"
                } else {
                    "CREATE TABLE t(x);"
                }).unwrap();
                drop(connection);
            }
            "keyless" => crate::foreign_file_refusal::make_keyless_encrypted_file(&path, &dir.join("backup")),
            "empty" => fs::write(&path, b"").unwrap(),
            "missing" => {}
            "directory" => fs::create_dir(&path).unwrap(),
            #[cfg(unix)]
            "symlink" => std::os::unix::fs::symlink(dir.join("missing"), &path).unwrap(),
            _ => unreachable!(),
        }
        let snapshot = if matches!(label, "garbage" | "journal" | "wal" | "keyless") {
            let mut files: Vec<_> = fs::read_dir(&index).unwrap().map(|entry| {
                let entry = entry.unwrap();
                (entry.file_name(), fs::read(entry.path()).unwrap())
            }).collect();
            files.sort();
            Some(files)
        } else {
            None
        };
        let hash = if matches!(label, "sqlite-0" | "sqlite-7") {
            Some(Sha256::digest(fs::read(&path).unwrap()))
        } else {
            None
        };
        assert_eq!(location::is_foreign_store_file(&path), expected, "{label}");
        if let Some(before) = snapshot {
            let mut after: Vec<_> = fs::read_dir(&index).unwrap().map(|entry| {
                let entry = entry.unwrap();
                (entry.file_name(), fs::read(entry.path()).unwrap())
            }).collect();
            after.sort();
            assert_eq!(after, before, "{label}: directory and file bytes changed");
        }
        if let Some(before) = hash {
            assert_eq!(Sha256::digest(fs::read(&path).unwrap()), before, "{label}: database changed");
        }
        if matches!(label, "ting" | "sqlite-0" | "sqlite-7" | "keyless") {
            assert!(!index.join("db.key").exists(), "{label}: unexpected key");
        }
    }
}

#[cfg(unix)]
#[test]
fn unreadable_store_is_kept() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TempDir::new("unreadable-store");
    let path = dir.join("index/ccting.db");
    drop(Store::open_writer(&path).unwrap());
    assert!(!dir.join("index/db.key").exists());
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(fs::read(&path).is_err(), "unreadable store scenario cannot be set up as root");
    let kept = location::is_foreign_store_file(&path);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    assert!(kept);
}
