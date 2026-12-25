// codechi:test zit
use std::fs;
use std::path::Path;

use store::location::{
    remove_ting_entries_in as remove, DiskEntryRemoval, EntryRemoval, KeptEntry, KeptReason,
    RemovalFailure, GITIGNORE_CONTENT,
};

use crate::temp_dir::TempDir;

#[test]
fn remove_ting_entries_in() {
    use KeptReason::{EditedGitignore, Foreign, KeyHeld, Lock};

    let ting_files = [
        "ccting.db", "ccting.db-wal", "ccting.db-shm", "ccting.db-journal",
        "ccting.db.cold.shard", "ccting-own-3.db", "ccting-own-3.db-wal",
        "ccting-own-3.db-shm", "ccting-search.db", "ccting-search-delta.db",
        "ccting-search-base-4.db", "ccting-search-base-4.db-wal",
        "ccting-search-base-4.db-shm", "ccting-own-3.search.db",
        "ccting-own-3.search-delta.db", "ccting-own-3.search-base-4.db",
        "ccting-search-base-4.db.tmp", "ccting-search-base-4.db.shard",
        "ccting-search.db.tables.shard", "ccting-search-base-4.db.tmp-wal",
        "ccting.db.seed-123-ab12cd34.tmp",
        "ccting.db.seed-123-ab12cd34.tmp-journal",
        "ccting.db.seed-123-ab12cd34.tmp-search.db",
        "ccting.db.seed-123-ab12cd34.tmp-search-delta.db",
        "ccting.db.seed-123-ab12cd34.tmp-search-base-3.db", "db.key", "errors.log",
    ];
    let edited = format!("{GITIGNORE_CONTENT}extra\n");
    let old_ignore = "# Ting data files\n";
    let cases: &[(&str, &str, &[(&str, KeptReason)], bool)] = &[
        ("missing", "missing", &[], false),
        ("requested", "requested", &[], false),
        ("index-file", "file", &[("", Foreign)], true),
        ("empty", "empty", &[], false),
        ("ting-entries", "ting", &[], false),
        ("ting-empty-wal", "ting-empty-wal", &[], false),
        ("ting-empty-journal", "ting-empty-journal", &[], false),
        ("ting-journal", "ting-journal", &[("ccting.db", Foreign), ("ccting.db-journal", Foreign)], true),
        ("ting-wal", "ting-wal", &[("ccting.db", Foreign), ("ccting.db-wal", Foreign)], true),
        ("empty-store-empty-journal", "empty-store-empty-journal", &[], false),
        ("foreign-own-stores", "foreign-own-stores", &[("ccting-own-2.db", Foreign), ("ccting-own-3.db", Foreign)], true),
        ("empty-store", "empty-store", &[], false),
        ("foreign-store", "foreign-store", &[("ccting.db", Foreign), ("ccting.db-shm", Foreign), ("ccting.db-wal", Foreign), ("db.key", Foreign)], true),
        ("keyed-journal", "keyed-journal", &[("ccting.db", Foreign), ("ccting.db-journal", Foreign), ("db.key", Foreign)], true),
        ("keyed-wal", "keyed-wal", &[("ccting.db", Foreign), ("ccting.db-wal", Foreign), ("db.key", Foreign)], true),
        ("keyed-bare", "keyed-bare", &[("ccting.db", Foreign), ("db.key", Foreign)], true),
        ("keyless-sidecars", "keyless-sidecars", &[("ccting.db", Foreign), ("ccting.db-journal", Foreign), ("ccting.db-wal", Foreign)], true),
        ("invalid-header-sidecars", "invalid-header-sidecars", &[("ccting.db", Foreign), ("ccting.db-journal", Foreign), ("ccting.db-wal", Foreign), ("db.key", Foreign)], true),
        ("rebuild-invalid-header", "rebuild-invalid-header", &[("db.key", KeyHeld), ("rebuild/ccting.db", Foreign), ("rebuild/ccting.db-journal", Foreign)], true),
        ("invalid-header", "invalid-header", &[("ccting.db", Foreign), ("db.key", Foreign)], true),
        ("sqlite-0", "sqlite-0", &[("ccting.db", Foreign)], true),
        ("sqlite-7", "sqlite-7", &[("ccting.db", Foreign)], true),
        ("rebuild-headerless", "rebuild-headerless", &[("rebuild/ccting.db", Foreign)], true),
        ("locks", "locks", &[("ccting.db", Foreign), ("ccting.db-wal", Foreign), ("db.key", Foreign), ("rebuild.pid", Lock), ("writer.pid", Lock)], true),
        ("foreign-files", "foreign", &[
            ("ccting-own-03.db", Foreign), ("ccting.db.bak", Foreign),
            ("ccting.search.db", Foreign), ("notes.txt", Foreign),
        ], true),
        ("foreign-directory", "directory", &[("other", Foreign)], true),
        ("rebuild-foreign-file", "rebuild-file", &[("rebuild/notes.txt", Foreign)], true),
        ("rebuild-subfolder", "rebuild-dir", &[("rebuild/nested", Foreign)], true),
        ("key-directory", "key-dir", &[("db.key", Foreign)], true),
        ("store-directory-holds-key", "store-dir", &[("ccting.db", Foreign), ("db.key", Foreign)], true),
        ("edited-gitignore", "edited", &[(".gitignore", EditedGitignore)], true),
        ("old-gitignore", "old", &[(".gitignore", EditedGitignore)], true),
    ];
    for &(label, setup, expected, exists) in cases {
        let dir = TempDir::new(label);
        let root = dir.join("project");
        let index = root.join("idx");
        fs::create_dir_all(&root).unwrap();
        if setup == "file" {
            fs::write(&index, b"foreign index").unwrap();
        } else if setup != "missing" {
            fs::create_dir(&index).unwrap();
            match setup {
                "requested" => {
                    fs::create_dir(root.join(".ccting")).unwrap();
                    fs::write(root.join(".ccting/keep"), b"sibling").unwrap();
                    fs::write(index.join("ccting.db"), b"").unwrap();
                }
                "ting" => {
                    for name in ting_files {
                        if matches!(name, "ccting.db" | "ccting.db-wal" | "ccting.db-shm" | "ccting.db-journal" | "ccting-own-3.db-wal" | "db.key") {
                            continue;
                        }
                        fs::write(index.join(name), if name == "ccting-own-3.db" { &b""[..] } else { &b"ting"[..] }).unwrap();
                    }
                    drop(store::Store::open_writer(&index.join("ccting.db")).unwrap());
                    assert!(!index.join("db.key").exists(), "{label}");
                    fs::write(index.join("db.key"), [b'k'; 32]).unwrap();
                    assert!(!index.join("ccting.db-wal").exists(), "{label}");
                    assert!(!index.join("ccting.db-journal").exists(), "{label}");
                    fs::write(index.join(".gitignore"), GITIGNORE_CONTENT).unwrap();
                    fs::create_dir(index.join("rebuild")).unwrap();
                    for name in [
                        "ccting.db", "ccting.db-wal", "ccting.db-shm", "ccting.db-journal",
                        "ccting-own-3.db", "ccting-own-3.db-wal", "ccting-own-3.db-shm", "ccting-own-3.db-journal",
                        "ccting-search.db", "ccting-search-delta.db", "ccting-search-base-2.db",
                        "ccting-search-base-2.db-wal", "ccting-search-base-2.db-shm", "ccting-search-base-2.db-journal",
                        "ccting-own-3.search.db", "ccting-own-3.search-delta.db", "ccting-own-3.search-base-2.db",
                    ] {
                        if matches!(name, "ccting.db-wal" | "ccting.db-journal" | "ccting-own-3.db-wal" | "ccting-own-3.db-journal") {
                            continue;
                        }
                        fs::write(index.join("rebuild").join(name), if name == "ccting.db" || name == "ccting-own-3.db" { &b""[..] } else { &b"staging"[..] }).unwrap();
                    }
                }
                "ting-empty-wal" | "ting-empty-journal" | "ting-journal" | "ting-wal" => {
                    drop(store::Store::open_writer(&index.join("ccting.db")).unwrap());
                    assert!(!index.join("ccting.db-wal").exists(), "{label}");
                    assert!(!index.join("ccting.db-journal").exists(), "{label}");
                    let side = if matches!(setup, "ting-empty-wal" | "ting-wal") {
                        "ccting.db-wal"
                    } else {
                        "ccting.db-journal"
                    };
                    let bytes = match setup {
                        "ting-wal" => b"wal bytes".to_vec(),
                        "ting-journal" => {
                            let mut journal = vec![0; 512];
                            journal[..8].copy_from_slice(&[0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7]);
                            journal
                        }
                        _ => vec![],
                    };
                    fs::write(index.join(side), bytes).unwrap();
                }
                "empty-store-empty-journal" => {
                    fs::write(index.join("ccting.db"), b"").unwrap();
                    fs::write(index.join("ccting.db-journal"), b"").unwrap();
                }
                "foreign-own-stores" => {
                    drop(store::Store::open_writer(&index.join("ccting.db")).unwrap());
                    let connection = rusqlite::Connection::open(index.join("ccting-own-2.db")).unwrap();
                    connection.execute_batch("CREATE TABLE t(x); PRAGMA user_version = 7;").unwrap();
                    drop(connection);
                    fs::write(index.join("ccting-own-3.db"), vec![b'x'; 4096]).unwrap();
                }
                "empty-store" => {
                    fs::write(index.join("ccting.db"), b"").unwrap();
                    fs::write(index.join("db.key"), b"contents").unwrap();
                }
                "foreign-store" => {
                    fs::write(index.join("ccting.db"), vec![b'x'; 4096]).unwrap();
                    for name in ["ccting.db-wal", "ccting.db-shm", "db.key", "ccting-search.db"] {
                        fs::write(index.join(name), b"contents").unwrap();
                    }
                }
                "keyed-journal" | "keyed-wal" | "keyed-bare" | "keyless-sidecars" | "invalid-header-sidecars" => {
                    let bytes = if setup == "invalid-header-sidecars" {
                        let mut bytes = b"SQLite format 3\0".to_vec();
                        bytes.extend([0; 100]);
                        bytes
                    } else {
                        vec![b'x'; 4096]
                    };
                    fs::write(index.join("ccting.db"), bytes).unwrap();
                    if matches!(setup, "keyed-journal" | "keyless-sidecars" | "invalid-header-sidecars") {
                        let mut journal = vec![0; 512];
                        journal[..8].copy_from_slice(&[0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7]);
                        fs::write(index.join("ccting.db-journal"), journal).unwrap();
                    }
                    if matches!(setup, "keyed-wal" | "keyless-sidecars" | "invalid-header-sidecars") {
                        fs::write(index.join("ccting.db-wal"), b"wal bytes").unwrap();
                    }
                    if setup != "keyless-sidecars" {
                        fs::write(index.join("db.key"), [b'k'; 32]).unwrap();
                    }
                    fs::write(index.join("ccting-search.db"), b"").unwrap();
                }
                "rebuild-invalid-header" => {
                    fs::create_dir(index.join("rebuild")).unwrap();
                    let mut bytes = b"SQLite format 3\0".to_vec();
                    bytes.extend([0; 100]);
                    fs::write(index.join("rebuild/ccting.db"), bytes).unwrap();
                    let mut journal = vec![0; 512];
                    journal[..8].copy_from_slice(&[0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7]);
                    fs::write(index.join("rebuild/ccting.db-journal"), journal).unwrap();
                    fs::write(index.join("db.key"), [b'k'; 32]).unwrap();
                }
                "invalid-header" => {
                    let mut bytes = b"SQLite format 3\0".to_vec();
                    bytes.extend([0; 100]);
                    fs::write(index.join("ccting.db"), bytes).unwrap();
                    fs::write(index.join("db.key"), [b'k'; 32]).unwrap();
                }
                "sqlite-0" | "sqlite-7" => {
                    let connection = rusqlite::Connection::open(index.join("ccting.db")).unwrap();
                    connection.execute_batch(if setup == "sqlite-7" {
                        "CREATE TABLE t(x); PRAGMA user_version = 7;"
                    } else {
                        "CREATE TABLE t(x);"
                    }).unwrap();
                    drop(connection);
                }
                "rebuild-headerless" => {
                    fs::create_dir(index.join("rebuild")).unwrap();
                    fs::write(index.join("rebuild/ccting.db"), vec![b'x'; 4096]).unwrap();
                }
                "locks" => {
                    for name in ["writer.pid", "rebuild.pid", "db.key", "ccting.db-wal", "ccting-search.db"] {
                        fs::write(index.join(name), b"contents").unwrap();
                    }
                    fs::write(index.join("ccting.db"), b"").unwrap();
                }
                "foreign" => {
                    for name in ["notes.txt", "ccting.db.bak", "ccting-own-03.db", "ccting.search.db", "db.key"] {
                        fs::write(index.join(name), b"untouched").unwrap();
                    }
                    fs::write(index.join("ccting.db"), b"").unwrap();
                }
                "directory" => {
                    fs::create_dir(index.join("other")).unwrap();
                    fs::write(index.join("db.key"), b"untouched").unwrap();
                }
                "rebuild-file" | "rebuild-dir" => {
                    fs::create_dir(index.join("rebuild")).unwrap();
                    fs::write(index.join("rebuild/ccting.db"), b"").unwrap();
                    fs::write(index.join("db.key"), b"untouched").unwrap();
                    if setup == "rebuild-file" {
                        fs::write(index.join("rebuild/notes.txt"), b"foreign").unwrap();
                    } else {
                        fs::create_dir(index.join("rebuild/nested")).unwrap();
                        fs::write(index.join("rebuild/nested/file"), b"nested").unwrap();
                    }
                }
                "key-dir" => {
                    fs::create_dir(index.join("db.key")).unwrap();
                    fs::write(index.join("ccting.db"), b"").unwrap();
                }
                "store-dir" => {
                    fs::create_dir(index.join("ccting.db")).unwrap();
                    fs::write(index.join("db.key"), b"untouched").unwrap();
                }
                "edited" | "old" => {
                    fs::write(index.join(".gitignore"), if setup == "edited" { edited.as_str() } else { old_ignore }).unwrap();
                    fs::write(index.join("db.key"), b"untouched").unwrap();
                }
                _ => {}
            }
        }
        let sqlite_before = if matches!(setup, "sqlite-0" | "sqlite-7") {
            Some(fs::read(index.join("ccting.db")).unwrap())
        } else {
            None
        };
        let own_before = if setup == "foreign-own-stores" {
            Some(fs::read(index.join("ccting-own-2.db")).unwrap())
        } else {
            None
        };
        let ting_side_before = if matches!(setup, "ting-journal" | "ting-wal") {
            let side = if setup == "ting-journal" { "ccting.db-journal" } else { "ccting.db-wal" };
            Some((side, fs::read(index.join("ccting.db")).unwrap(), fs::read(index.join(side)).unwrap()))
        } else {
            None
        };
        let report = remove(&DiskEntryRemoval, &root, Some("idx"));
        if let Some((side, store_before, side_before)) = ting_side_before {
            assert_eq!(fs::read(index.join("ccting.db")).unwrap(), store_before, "{label}");
            assert_eq!(fs::read(index.join(side)).unwrap(), side_before, "{label}");
        }
        if let Some(before) = own_before {
            assert_eq!(fs::read(index.join("ccting-own-2.db")).unwrap(), before, "{label}");
            assert_eq!(fs::read(index.join("ccting-own-3.db")).unwrap(), vec![b'x'; 4096], "{label}");
            assert!(!index.join("ccting.db").exists(), "{label}");
        }
        if let Some(before) = sqlite_before {
            assert_eq!(fs::read(index.join("ccting.db")).unwrap(), before, "{label}: database changed");
        }
        assert!(report.not_removed.is_empty());
        assert_eq!(report.failure, None);
        let wanted: Vec<_> = expected.iter().map(|(name, reason)| KeptEntry {
            path: if name.is_empty() { index.clone() } else { index.join(name) }, reason: *reason,
        }).collect();
        assert_eq!(report.kept, wanted, "{label}: kept entries and order");
        assert!(report.unlinked.is_empty(), "{label}: unlinked entries");
        assert_eq!(index.exists(), exists, "{label}: index existence");
        match setup {
            "requested" => assert_eq!(fs::read(root.join(".ccting/keep")).unwrap(), b"sibling", "{label}"),
            "file" => assert_eq!(fs::read(&index).unwrap(), b"foreign index", "{label}"),
            "foreign-store" => {
                let mut names: Vec<_> = fs::read_dir(&index).unwrap()
                    .map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
                names.sort();
                assert_eq!(names, ["ccting.db", "ccting.db-shm", "ccting.db-wal", "db.key"], "{label}");
                assert_eq!(fs::read(index.join("ccting.db")).unwrap(), vec![b'x'; 4096], "{label}");
                for name in ["ccting.db-shm", "ccting.db-wal", "db.key"] {
                    assert_eq!(fs::read(index.join(name)).unwrap(), b"contents", "{label}: {name}");
                }
                assert!(!index.join("ccting-search.db").exists(), "{label}");
            }
            "keyed-journal" | "keyed-wal" | "keyed-bare" | "keyless-sidecars" | "invalid-header-sidecars" => {
                let mut names: Vec<_> = fs::read_dir(&index).unwrap()
                    .map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
                names.sort();
                let expected_names: &[&str] = match setup {
                    "keyed-journal" => &["ccting.db", "ccting.db-journal", "db.key"],
                    "keyed-wal" => &["ccting.db", "ccting.db-wal", "db.key"],
                    "keyed-bare" => &["ccting.db", "db.key"],
                    "keyless-sidecars" => &["ccting.db", "ccting.db-journal", "ccting.db-wal"],
                    "invalid-header-sidecars" => &["ccting.db", "ccting.db-journal", "ccting.db-wal", "db.key"],
                    _ => unreachable!(),
                };
                assert_eq!(names, expected_names, "{label}");
                let bytes = fs::read(index.join("ccting.db")).unwrap();
                if setup == "invalid-header-sidecars" {
                    assert_eq!(&bytes[..16], b"SQLite format 3\0", "{label}");
                    assert_eq!(&bytes[16..], &[0; 100], "{label}");
                } else {
                    assert_eq!(bytes, vec![b'x'; 4096], "{label}");
                }
                if matches!(setup, "keyed-journal" | "keyless-sidecars" | "invalid-header-sidecars") {
                    let journal = fs::read(index.join("ccting.db-journal")).unwrap();
                    assert_eq!(&journal[..8], &[0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7], "{label}");
                    assert_eq!(&journal[8..], &[0; 504], "{label}");
                }
                if matches!(setup, "keyed-wal" | "keyless-sidecars" | "invalid-header-sidecars") {
                    assert_eq!(fs::read(index.join("ccting.db-wal")).unwrap(), b"wal bytes", "{label}");
                } else {
                    assert!(!index.join("ccting.db-wal").exists(), "{label}");
                }
                if setup != "keyless-sidecars" {
                    assert_eq!(fs::read(index.join("db.key")).unwrap(), [b'k'; 32], "{label}");
                }
                assert!(!index.join("ccting.db-shm").exists(), "{label}");
            }
            "invalid-header" => {
                let bytes = fs::read(index.join("ccting.db")).unwrap();
                assert_eq!(&bytes[..16], b"SQLite format 3\0", "{label}");
                assert_eq!(&bytes[16..], &[0; 100], "{label}");
                assert_eq!(fs::read(index.join("db.key")).unwrap(), [b'k'; 32], "{label}");
                assert!(!index.join("ccting.db-shm").exists(), "{label}");
                assert!(!index.join("ccting.db-wal").exists(), "{label}");
            }
            "rebuild-invalid-header" => {
                let bytes = fs::read(index.join("rebuild/ccting.db")).unwrap();
                assert_eq!(&bytes[..16], b"SQLite format 3\0", "{label}");
                assert_eq!(&bytes[16..], &[0; 100], "{label}");
                let journal = fs::read(index.join("rebuild/ccting.db-journal")).unwrap();
                assert_eq!(&journal[..8], &[0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7], "{label}");
                assert_eq!(&journal[8..], &[0; 504], "{label}");
                assert_eq!(fs::read(index.join("db.key")).unwrap(), [b'k'; 32], "{label}");
                assert!(!index.join("rebuild/ccting.db-shm").exists(), "{label}");
            }
            "rebuild-headerless" => {
                assert!(index.join("rebuild").is_dir(), "{label}");
                assert_eq!(fs::read(index.join("rebuild/ccting.db")).unwrap(), vec![b'x'; 4096], "{label}");
                assert!(!index.join("rebuild/ccting.db-shm").exists(), "{label}");
            }
            "locks" => {
                for name in ["writer.pid", "rebuild.pid"] {
                    assert_eq!(fs::read(index.join(name)).unwrap(), b"contents", "{label}: {name}");
                }
                assert_eq!(fs::read(index.join("ccting.db")).unwrap(), b"", "{label}");
                for name in ["ccting.db-wal", "db.key"] {
                    assert_eq!(fs::read(index.join(name)).unwrap(), b"contents", "{label}: {name}");
                }
                assert!(!index.join("ccting-search.db").exists(), "{label}");
            }
            "foreign" => {
                for name in ["notes.txt", "ccting.db.bak", "ccting-own-03.db", "ccting.search.db"] {
                    assert_eq!(fs::read(index.join(name)).unwrap(), b"untouched", "{label}: {name}");
                }
                assert!(!index.join("ccting.db").exists(), "{label}");
            }
            "directory" => assert!(index.join("other").is_dir(), "{label}"),
            "rebuild-file" => {
                assert_eq!(fs::read(index.join("rebuild/notes.txt")).unwrap(), b"foreign", "{label}");
                assert!(!index.join("rebuild/ccting.db").exists(), "{label}");
            }
            "rebuild-dir" => {
                assert_eq!(fs::read(index.join("rebuild/nested/file")).unwrap(), b"nested", "{label}");
                assert!(!index.join("rebuild/ccting.db").exists(), "{label}");
            }
            "key-dir" => {
                assert!(index.join("db.key").is_dir(), "{label}");
                assert!(!index.join("ccting.db").exists(), "{label}");
            }
            "store-dir" => {
                assert!(index.join("ccting.db").is_dir(), "{label}");
                assert_eq!(fs::read(index.join("db.key")).unwrap(), b"untouched", "{label}");
            }
            "edited" => assert_eq!(fs::read(index.join(".gitignore")).unwrap(), edited.as_bytes(), "{label}"),
            "old" => assert_eq!(fs::read(index.join(".gitignore")).unwrap(), old_ignore.as_bytes(), "{label}"),
            _ => {}
        }
        if matches!(setup, "foreign" | "directory" | "rebuild-file" | "rebuild-dir" | "edited" | "old") {
            assert!(!index.join("db.key").exists(), "{label}: key removed");
        }
    }
}

#[test]
fn keyless_store_file_is_kept() {
    let dir = TempDir::new("remove-keyless-store");
    let root = dir.join("project");
    let index = root.join("idx");
    let file = index.join("ccting.db");
    crate::foreign_file_refusal::make_keyless_encrypted_file(&file, &dir.join("backup"));
    let before = fs::read(&file).unwrap();
    let report = remove(&DiskEntryRemoval, &root, Some("idx"));
    assert_eq!(report.kept, [KeptEntry { path: file.clone(), reason: KeptReason::Foreign }]);
    assert!(report.unlinked.is_empty());
    assert!(report.not_removed.is_empty());
    assert_eq!(report.failure, None);
    assert!(index.is_dir());
    assert_eq!(fs::read(file).unwrap(), before);
    assert!(!index.join("ccting.db-shm").exists());
    assert!(!index.join("ccting.db-wal").exists());
}

#[test]
fn a_failure_in_the_middle_stops_the_removal() {
    struct FailOn(std::path::PathBuf);
    impl EntryRemoval for FailOn {
        fn remove_file(&self, path: &Path) -> std::io::Result<()> {
            if path == self.0.as_path() {
                return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "injected"));
            }
            DiskEntryRemoval.remove_file(path)
        }

        fn remove_dir(&self, path: &Path) -> std::io::Result<()> {
            if path == self.0.as_path() {
                return Err(std::io::Error::new(std::io::ErrorKind::PermissionDenied, "injected"));
            }
            DiskEntryRemoval.remove_dir(path)
        }
    }

    let cases: [(&str, &str, &[&str]); 2] = [
        ("remove-failure", "", &["ccting.db", "ccting.db-shm", "db.key"]),
        ("rebuild-remove-failure", "rebuild", &["db.key", "rebuild", "rebuild/ccting.db", "rebuild/ccting.db-shm"]),
    ];
    for (label, folder, not_removed) in cases {
        let dir = TempDir::new(label);
        let root = dir.join("project");
        let index = root.join("idx");
        let stores = index.join(folder);
        fs::create_dir_all(&stores).unwrap();
        for path in [stores.join("ccting-search.db"), stores.join("ccting.db-shm"), index.join("db.key")] {
            fs::write(path, b"contents").unwrap();
        }
        fs::write(stores.join("ccting.db"), b"").unwrap();
        let report = remove(&FailOn(stores.join("ccting.db-shm")), &root, Some("idx"));
        assert_eq!(report.failure, Some(RemovalFailure {
            path: stores.join("ccting.db-shm"), kind: std::io::ErrorKind::PermissionDenied,
            message: "injected".into(),
        }), "{label}");
        assert!(report.kept.is_empty(), "{label}");
        assert!(report.unlinked.is_empty(), "{label}");
        let wanted: Vec<_> = not_removed.iter().map(|name| index.join(name)).collect();
        assert_eq!(report.not_removed, wanted, "{label}");
        assert!(!stores.join("ccting-search.db").exists(), "{label}");
        for path in [stores.join("ccting.db-shm"), index.join("db.key")] {
            assert_eq!(fs::read(&path).unwrap(), b"contents", "{label}: {}", path.display());
        }
        assert_eq!(fs::read(stores.join("ccting.db")).unwrap(), b"", "{label}");
    }
}

#[cfg(unix)]
#[test]
fn unreadable_store_file_is_kept() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TempDir::new("remove-unreadable-store");
    let root = dir.join("project");
    let index = root.join("idx");
    let file = index.join("ccting.db");
    fs::create_dir_all(&index).unwrap();
    fs::write(&file, vec![b'x'; 4096]).unwrap();
    fs::write(index.join("db.key"), [b'k'; 32]).unwrap();
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    assert!(fs::read(&file).is_err(), "unreadable store scenario cannot be set up as root");
    let report = remove(&DiskEntryRemoval, &root, Some("idx"));
    assert_eq!(report.kept, [
        KeptEntry { path: file.clone(), reason: KeptReason::Foreign },
        KeptEntry { path: index.join("db.key"), reason: KeptReason::Foreign },
    ]);
    assert!(report.unlinked.is_empty());
    assert!(report.not_removed.is_empty());
    assert_eq!(report.failure, None);
    fs::set_permissions(&file, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(fs::read(&file).unwrap(), vec![b'x'; 4096]);
    assert_eq!(fs::read(index.join("db.key")).unwrap(), [b'k'; 32]);
}

fn check_ting_named_links(link_file: fn(&Path, &Path), link_dir: fn(&Path, &Path)) {
    let dir = TempDir::new("ting-named-links");
    let root = dir.join("project");
    let index = root.join("idx");
    let target_file = dir.join("target-file");
    let target_dir = dir.join("target-dir");
    fs::create_dir_all(&index).unwrap();
    fs::write(&target_file, b"outside file").unwrap();
    fs::create_dir(&target_dir).unwrap();
    fs::write(target_dir.join("inside"), b"outside directory").unwrap();
    link_file(&target_file, &index.join("ccting-search.db"));
    link_dir(&target_dir, &index.join("rebuild"));
    link_dir(&dir.join("missing"), &index.join("ccting.db"));
    let report = remove(&DiskEntryRemoval, &root, Some("idx"));
    assert!(report.not_removed.is_empty());
    assert_eq!(report.failure, None);
    assert!(report.kept.is_empty());
    assert_eq!(report.unlinked, [index.join("ccting-search.db"), index.join("ccting.db"), index.join("rebuild")]);
    assert!(!index.exists());
    assert_eq!(fs::read(&target_file).unwrap(), b"outside file");
    assert_eq!(fs::read(target_dir.join("inside")).unwrap(), b"outside directory");

    let second_root = dir.join("second-project");
    let second_index = second_root.join("idx");
    fs::create_dir_all(second_index.join("rebuild")).unwrap();
    link_file(&target_file, &second_index.join("rebuild/ccting-search.db"));
    let report = remove(&DiskEntryRemoval, &second_root, Some("idx"));
    assert!(report.not_removed.is_empty());
    assert_eq!(report.failure, None);
    assert!(report.kept.is_empty());
    assert_eq!(report.unlinked, [second_index.join("rebuild/ccting-search.db")]);
    assert!(!second_index.exists());
    assert_eq!(fs::read(&target_file).unwrap(), b"outside file");
}

fn check_foreign_and_gitignore_links(link_file: fn(&Path, &Path)) {
    let dir = TempDir::new("foreign-index-links");
    let root = dir.join("project");
    let index = root.join("idx");
    let target = dir.join("target");
    fs::create_dir_all(&index).unwrap();
    fs::write(&target, b"outside").unwrap();
    link_file(&target, &index.join("foreign"));
    link_file(&target, &index.join(".gitignore"));
    fs::create_dir(index.join("rebuild")).unwrap();
    link_file(&target, &index.join("rebuild/foreign"));
    link_file(&target, &index.join("rebuild/ccting-search.db"));
    fs::write(index.join("db.key"), b"key").unwrap();
    let report = remove(&DiskEntryRemoval, &root, Some("idx"));
    assert!(report.not_removed.is_empty());
    assert_eq!(report.failure, None);
    assert_eq!(report.kept, [
        KeptEntry { path: index.join(".gitignore"), reason: KeptReason::Link },
        KeptEntry { path: index.join("foreign"), reason: KeptReason::Link },
        KeptEntry { path: index.join("rebuild/foreign"), reason: KeptReason::Link },
    ]);
    assert_eq!(report.unlinked, [index.join("rebuild/ccting-search.db")]);
    assert!(fs::symlink_metadata(index.join("rebuild/ccting-search.db")).is_err());
    for name in ["foreign", ".gitignore", "rebuild/foreign"] {
        assert!(fs::symlink_metadata(index.join(name)).unwrap().file_type().is_symlink());
    }
    assert!(!index.join("db.key").exists());
    assert_eq!(fs::read(&target).unwrap(), b"outside");
}

fn check_key_links(link_file: fn(&Path, &Path)) {
    for (label, foreign_present) in [("key-link-unlinked", false), ("key-link-with-foreign-file", true)] {
        let dir = TempDir::new(label);
        let root = dir.join("project");
        let index = root.join("idx");
        let target = dir.join("key-target");
        fs::create_dir_all(&index).unwrap();
        fs::write(&target, b"outside key").unwrap();
        link_file(&target, &index.join("db.key"));
        fs::write(index.join("ccting.db"), b"").unwrap();
        if foreign_present { fs::write(index.join("notes.txt"), b"foreign").unwrap(); }
        let report = remove(&DiskEntryRemoval, &root, Some("idx"));
        assert!(report.not_removed.is_empty());
        assert_eq!(report.failure, None);
        if foreign_present {
            assert_eq!(report.kept, [
                KeptEntry { path: index.join("notes.txt"), reason: KeptReason::Foreign },
            ], "{label}");
            assert_eq!(report.unlinked, [index.join("db.key")], "{label}");
            assert!(fs::symlink_metadata(index.join("db.key")).is_err(), "{label}");
            assert_eq!(fs::read(index.join("notes.txt")).unwrap(), b"foreign", "{label}");
            assert!(!index.join("ccting.db").exists(), "{label}");
        } else {
            assert!(report.kept.is_empty(), "{label}");
            assert_eq!(report.unlinked, [index.join("db.key")], "{label}");
            assert!(!index.exists(), "{label}");
        }
        assert_eq!(fs::read(&target).unwrap(), b"outside key", "{label}");
    }
}

fn check_symlinked_index(link_dir: fn(&Path, &Path)) {
    let dir = TempDir::new("symlinked-index");
    let other_root = dir.join("other-project");
    let linked_index = other_root.join("idx");
    let outside = dir.join("outside-dir");
    fs::create_dir(&other_root).unwrap();
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("ccting.db"), b"outside index").unwrap();
    link_dir(&outside, &linked_index);
    let report = remove(&DiskEntryRemoval, &other_root, Some("idx"));
    assert!(report.not_removed.is_empty());
    assert_eq!(report.failure, None);
    assert!(report.kept.is_empty());
    assert_eq!(report.unlinked, [linked_index.clone()]);
    assert!(fs::symlink_metadata(linked_index).is_err());
    assert_eq!(fs::read(outside.join("ccting.db")).unwrap(), b"outside index");
}

fn check_dangling_index(link_dir: fn(&Path, &Path)) {
    let dir = TempDir::new("dangling-index");
    let dangling_root = dir.join("dangling-project");
    let dangling_index = dangling_root.join("idx");
    fs::create_dir(&dangling_root).unwrap();
    link_dir(&dir.join("missing"), &dangling_index);
    let report = remove(&DiskEntryRemoval, &dangling_root, Some("idx"));
    assert!(report.not_removed.is_empty());
    assert_eq!(report.failure, None);
    assert!(report.kept.is_empty());
    assert_eq!(report.unlinked, [dangling_index.clone()]);
    assert!(fs::symlink_metadata(dangling_index).is_err());
}

#[cfg(unix)]
#[test]
fn ting_named_link_is_unlinked_and_its_target_untouched() {
    fn link(target: &Path, path: &Path) { std::os::unix::fs::symlink(target, path).unwrap(); }
    check_ting_named_links(link, link);
}

#[cfg(windows)]
#[test]
fn ting_named_link_is_unlinked_and_its_target_untouched() {
    fn file(target: &Path, path: &Path) { std::os::windows::fs::symlink_file(target, path).unwrap(); }
    fn dir(target: &Path, path: &Path) { std::os::windows::fs::symlink_dir(target, path).unwrap(); }
    check_ting_named_links(file, dir);
}

#[cfg(unix)]
#[test]
fn foreign_and_gitignore_links_are_kept() {
    fn link(target: &Path, path: &Path) { std::os::unix::fs::symlink(target, path).unwrap(); }
    check_foreign_and_gitignore_links(link);
    check_key_links(link);
}

#[cfg(windows)]
#[test]
fn foreign_and_gitignore_links_are_kept() {
    fn file(target: &Path, path: &Path) { std::os::windows::fs::symlink_file(target, path).unwrap(); }
    check_foreign_and_gitignore_links(file);
    check_key_links(file);
}

#[cfg(unix)]
#[test]
fn symlinked_index_folder_is_unlinked_and_its_target_untouched() {
    fn link(target: &Path, path: &Path) { std::os::unix::fs::symlink(target, path).unwrap(); }
    check_symlinked_index(link);
    check_dangling_index(link);
}

#[cfg(windows)]
#[test]
fn symlinked_index_folder_is_unlinked_and_its_target_untouched() {
    fn dir(target: &Path, path: &Path) { std::os::windows::fs::symlink_dir(target, path).unwrap(); }
    check_symlinked_index(dir);
    check_dangling_index(dir);
}

#[cfg(windows)]
#[test]
fn junctions_are_unlinked_or_kept_by_name() {
    fn junction(target: &Path, path: &Path) {
        let status = std::process::Command::new("cmd")
            .args(["/C", "mklink", "/J"])
            .arg(path)
            .arg(target)
            .status()
            .unwrap();
        assert!(status.success());
    }

    let dir = TempDir::new("junctions");
    let root = dir.join("project");
    let index = root.join("idx");
    let rebuild_target = dir.join("rebuild-target");
    let notes_target = dir.join("notes-target");
    fs::create_dir_all(&index).unwrap();
    for target in [&rebuild_target, &notes_target] {
        fs::create_dir(target).unwrap();
        fs::write(target.join("inside"), b"outside directory").unwrap();
    }
    junction(&rebuild_target, &index.join("rebuild"));
    junction(&notes_target, &index.join("notes"));
    let report = remove(&DiskEntryRemoval, &root, Some("idx"));
    assert!(report.not_removed.is_empty());
    assert_eq!(report.failure, None);
    assert_eq!(report.kept, [KeptEntry { path: index.join("notes"), reason: KeptReason::Link }]);
    assert_eq!(report.unlinked, [index.join("rebuild")]);
    assert!(fs::symlink_metadata(index.join("rebuild")).is_err());
    assert!(fs::symlink_metadata(index.join("notes")).unwrap().file_type().is_symlink());
    for target in [&rebuild_target, &notes_target] {
        assert_eq!(fs::read(target.join("inside")).unwrap(), b"outside directory");
    }

    check_symlinked_index(junction);
}
