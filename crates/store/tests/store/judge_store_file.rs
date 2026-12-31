// codechi:test zit
use std::fs;

use sha2::{Digest, Sha256};
use store::{location::{self, StoreFileVerdict}, Store};

use crate::temp_dir::TempDir;

#[test]
fn judge_store_file() {
    use StoreFileVerdict::{Foreign, Missing, Ting};

    let cases = [
        ("garbage", Foreign),
        ("ting", Ting),
        ("journal", Foreign),
        ("journal-directory", Foreign),
        ("wal", Foreign),
        ("empty-wal", Ting),
        ("empty-journal", Ting),
        ("sqlite-0", Foreign),
        ("sqlite-7", Foreign),
        ("keyless", Foreign),
        ("empty", Ting),
        ("missing", Missing),
        ("directory", Foreign),
        ("empty-with-wal", Foreign),
        ("empty-with-journal", Foreign),
        ("empty-with-empty-journal", Ting),
        ("rebuild-ting", Foreign),
        ("rebuild-empty", Ting),
        #[cfg(unix)]
        ("symlink", Missing),
    ];
    for (label, expected) in cases {
        let dir = TempDir::new(label);
        let index = if label.starts_with("rebuild-") { dir.join("rebuild") } else { dir.join("index") };
        fs::create_dir(&index).unwrap();
        let path = index.join("ccting.db");
        match label {
            "garbage" => {
                fs::write(&path, vec![b'x'; 4096]).unwrap();
                fs::write(index.join("db.key"), [b'k'; 32]).unwrap();
            }
            "ting" | "journal" | "journal-directory" | "wal" | "empty-wal" | "empty-journal" | "rebuild-ting" => {
                drop(Store::open_writer(&path).unwrap());
                assert!(fs::metadata(&path).unwrap().len() > 0, "{label}");
                assert!(!index.join("db.key").exists(), "{label}");
                assert!(!index.join("ccting.db-journal").exists(), "{label}");
                assert!(!index.join("ccting.db-wal").exists(), "{label}");
                if label == "journal" {
                    let mut journal = vec![0; 512];
                    journal[..8].copy_from_slice(&[0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7]);
                    fs::write(index.join("ccting.db-journal"), journal).unwrap();
                } else if label == "journal-directory" {
                    fs::create_dir(index.join("ccting.db-journal")).unwrap();
                } else if label == "wal" {
                    fs::write(index.join("ccting.db-wal"), b"wal bytes").unwrap();
                } else if label == "empty-wal" {
                    fs::write(index.join("ccting.db-wal"), b"").unwrap();
                } else if label == "empty-journal" {
                    fs::write(index.join("ccting.db-journal"), b"").unwrap();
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
            "empty" | "rebuild-empty" => fs::write(&path, b"").unwrap(),
            "empty-with-empty-journal" => {
                fs::write(&path, b"").unwrap();
                fs::write(index.join("ccting.db-journal"), b"").unwrap();
            }
            "empty-with-wal" | "empty-with-journal" => {
                fs::write(&path, b"").unwrap();
                let side = if label == "empty-with-wal" { "ccting.db-wal" } else { "ccting.db-journal" };
                fs::write(index.join(side), b"sidecar bytes").unwrap();
            }
            "missing" => {}
            "directory" => fs::create_dir(&path).unwrap(),
            #[cfg(unix)]
            "symlink" => {
                fs::write(dir.join("foreign-target"), vec![b'x'; 4096]).unwrap();
                std::os::unix::fs::symlink(dir.join("foreign-target"), &path).unwrap();
            }
            _ => unreachable!(),
        }
        let snapshot = if matches!(label, "garbage" | "journal" | "wal" | "keyless" | "empty-with-wal" | "empty-with-journal" | "rebuild-ting") {
            let mut files: Vec<_> = fs::read_dir(&index).unwrap().map(|entry| {
                let entry = entry.unwrap();
                (entry.file_name(), fs::read(entry.path()).unwrap())
            }).collect();
            files.sort();
            Some(files)
        } else {
            None
        };
        let hash = if matches!(label, "sqlite-0" | "sqlite-7" | "journal-directory") {
            Some(Sha256::digest(fs::read(&path).unwrap()))
        } else {
            None
        };
        assert_eq!(location::judge_store_file(&path), expected, "{label}");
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
        if label == "journal-directory" {
            assert!(index.join("ccting.db-journal").is_dir(), "{label}");
        }
        if label == "symlink" {
            assert_eq!(fs::read(dir.join("foreign-target")).unwrap(), vec![b'x'; 4096], "{label}");
        }
    }
}

#[test]
fn judge_store_file_content() {
    use StoreFileVerdict::{Foreign, Missing, Ting};

    for (label, content, guarded) in [
        ("rebuild-store", Ting, Foreign),
        ("rebuild-store-wal", Ting, Foreign),
        ("rebuild-empty", Ting, Ting),
        ("garbage", Foreign, Foreign),
        ("missing", Missing, Missing),
    ] {
        let dir = TempDir::new(label);
        let index = if label.starts_with("rebuild-") { dir.join("rebuild") } else { dir.join("index") };
        fs::create_dir(&index).unwrap();
        let path = index.join("ccting.db");
        let mut writer = None;
        match label {
            "rebuild-store" | "rebuild-store-wal" => {
                drop(Store::open_writer(&path).unwrap());
                if label == "rebuild-store-wal" {
                    let connection = rusqlite::Connection::open(&path).unwrap();
                    connection.execute_batch("PRAGMA journal_mode=WAL; CREATE TABLE fixture(x);").unwrap();
                    assert!(fs::metadata(index.join("ccting.db-wal")).unwrap().len() > 0, "{label}");
                    writer = Some(connection);
                }
            }
            "rebuild-empty" => fs::write(&path, b"").unwrap(),
            "garbage" => fs::write(&path, vec![b'x'; 4096]).unwrap(),
            "missing" => {}
            _ => unreachable!(),
        }
        assert_eq!(location::judge_store_file(&path), guarded, "{label}: guarded");
        assert_eq!(location::judge_store_file_content(&path), content, "{label}: content");
        drop(writer);
    }
}

#[cfg(unix)]
#[test]
fn unreadable_store_is_kept() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TempDir::new("unreadable-store");
    let path = dir.join("index/ccting.db");
    drop(Store::open_writer(&path).unwrap());
    fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(fs::read(&path).is_err(), "unreadable store scenario cannot be set up as root");
    let verdict = location::judge_store_file(&path);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(verdict, StoreFileVerdict::Unknown);
}
