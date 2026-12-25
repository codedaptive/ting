// codechi:test zit
use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use store::location::{
    remove_directory_in, EntryRemoval, DiskEntryRemoval, KeptEntry, KeptReason, RemovalFailure,
    RemovalReport, GITIGNORE_CONTENT,
};

use crate::temp_dir::TempDir;

#[test]
fn remove_directory_in_cases() {
    use KeptReason::{EditedGitignore, Foreign, KeyHeld, Lock};
    let mut invalid_header = b"SQLite format 3\0".to_vec();
    invalid_header.extend([0u8; 100]);
    let keyless_bytes = keyless_bytes();
    let journal = journal_lookalike();
    for (label, expected, exists) in [
        ("missing", vec![], false),
        ("empty", vec![], false),
        ("ting", vec![], false),
        ("foreign", vec![(".gitignore", EditedGitignore), ("ccting-own-3.db", Foreign), ("ccting-search-base-04.db", Foreign), ("ccting.db.bak", Foreign), ("ccting.search.db", Foreign), ("notes.txt", Foreign), ("rebuild/keep", Foreign)], true),
        ("rebuild-stray", vec![("rebuild/ccting.db", Foreign), ("rebuild/ccting.db-journal", Foreign), ("rebuild/stray.txt", Foreign)], true),
        ("rebuild-wal", vec![("rebuild/ccting.db", Foreign), ("rebuild/ccting.db-wal", Foreign)], true),
        ("rebuild-subfolder", vec![("rebuild/nested", Foreign)], true),
        ("rebuild-foreign", vec![("db.key", KeyHeld), ("rebuild/ccting.db", Foreign), ("rebuild/ccting.db-journal", Foreign)], true),
        ("held", vec![("ccting.db", Foreign), ("db.key", KeyHeld)], true),
        ("not-sqlite", vec![("ccting.db", Foreign), ("ccting.db-journal", Foreign), ("ccting.db-wal", Foreign), ("db.key", Foreign)], true),
        ("plain-v0", vec![("ccting.db", Foreign), ("ccting.db-journal", Foreign), ("db.key", Foreign)], true),
        ("plain-v7", vec![("ccting.db", Foreign), ("ccting.db-journal", Foreign), ("db.key", Foreign)], true),
        ("keyless", vec![("ccting.db", Foreign), ("ccting.db-journal", Foreign), ("ccting.db-wal", Foreign)], true),
        ("keyed-journal", vec![("ccting.db", Foreign), ("ccting.db-journal", Foreign), ("db.key", Foreign)], true),
        ("keyed-wal", vec![("ccting.db", Foreign), ("ccting.db-wal", Foreign), ("db.key", Foreign)], true),
        ("empty-store", vec![("ccting.db", Foreign), ("ccting.db-wal", Foreign)], true),
        ("dir-store-wal", vec![("ccting.db", Foreign), ("ccting.db-wal", Foreign)], true),
        ("missing-store-wal", vec![("ccting.db-wal", Foreign)], true),
        ("locks", vec![("rebuild.pid", Lock), ("writer.pid", Lock)], true),
        ("index-file", vec![("", Foreign)], true),
        ("requested", vec![], false),
    ] {
        let dir = TempDir::new(label);
        let root = dir.join("project");
        let index = root.join("idx");
        fs::create_dir_all(&root).unwrap();
        if label == "index-file" {
            fs::write(&index, b"index file").unwrap();
        } else if label != "missing" {
            fs::create_dir(&index).unwrap();
            match label {
                "ting" => {
                    for base in ["ccting.db", "ccting-search.db", "ccting-search-delta.db", "ccting-search-base-4.db"] {
                        for extension in ["", ".tmp", ".shard", ".tables.shard", ".cold.shard"] {
                            for side in ["", "-wal", "-shm", "-journal"] {
                                if base == "ccting.db" && extension.is_empty() && matches!(side, "-wal" | "-journal") { continue; }
                                fs::write(index.join(format!("{base}{extension}{side}")), b"ting").unwrap();
                            }
                        }
                    }
                    for base in ["ccting.db.seed-123-ab12cd34.tmp", "ccting.db.seed-123-ab12cd34.tmp-search.db", "ccting.db.seed-123-ab12cd34.tmp-search-delta.db", "ccting.db.seed-123-ab12cd34.tmp-search-base-3.db"] {
                        for side in ["", "-wal", "-shm", "-journal"] {
                            fs::write(index.join(format!("{base}{side}")), b"ting").unwrap();
                        }
                    }
                    for name in ["writer.pid.takeover", "rebuild.pid.takeover", "writer.pid.123.456.1.tmp", "rebuild.pid.123.456.1.tmp", "errors.log", "db.key"] {
                        fs::write(index.join(name), b"ting").unwrap();
                    }
                    fs::write(index.join(".gitignore"), GITIGNORE_CONTENT).unwrap();
                    for name in ["ccting.db", "ccting.db-shm", "db.key"] {
                        fs::remove_file(index.join(name)).unwrap();
                    }
                    store::Store::open_writer(&index.join("ccting.db")).unwrap().close().unwrap();
                    rusqlite::Connection::open(index.join("ccting.db")).unwrap().execute_batch("PRAGMA wal_checkpoint(TRUNCATE);").unwrap();
                    for name in ["ccting.db-wal", "ccting.db-shm"] {
                        let path = index.join(name);
                        if path.exists() { fs::remove_file(path).unwrap(); }
                    }
                    if !index.join("db.key").exists() { fs::write(index.join("db.key"), b"ting").unwrap(); }
                    for name in ["ccting.db-wal", "ccting.db-journal"] {
                        fs::write(index.join(name), b"").unwrap();
                    }
                }
                "not-sqlite" | "keyless" | "keyed-journal" | "keyed-wal" => {
                    let bytes = if label == "not-sqlite" { &invalid_header } else { &keyless_bytes };
                    fs::write(index.join("ccting.db"), bytes).unwrap();
                    if label != "keyed-wal" { fs::write(index.join("ccting.db-journal"), &journal).unwrap(); }
                    fs::write(index.join("ccting-search.db"), b"side").unwrap();
                    if label != "keyed-journal" { fs::write(index.join("ccting.db-wal"), b"side").unwrap(); }
                    if label != "keyless" { fs::write(index.join("db.key"), b"key").unwrap(); }
                }
                "plain-v0" | "plain-v7" => {
                    let connection = rusqlite::Connection::open(index.join("ccting.db")).unwrap();
                    connection.execute_batch("CREATE TABLE t(x); INSERT INTO t VALUES (1);").unwrap();
                    if label == "plain-v7" { connection.execute_batch("PRAGMA user_version = 7;").unwrap(); }
                    drop(connection);
                    fs::write(index.join("ccting.db-journal"), b"j").unwrap();
                    fs::write(index.join("db.key"), b"key").unwrap();
                }
                "empty-store" => {
                    fs::write(index.join("ccting.db"), b"").unwrap();
                    fs::write(index.join("ccting.db-wal"), b"side").unwrap();
                }
                "dir-store-wal" => {
                    fs::create_dir(index.join("ccting.db")).unwrap();
                    fs::write(index.join("ccting.db-wal"), b"side").unwrap();
                }
                "missing-store-wal" => {
                    fs::write(index.join("ccting.db-wal"), b"side").unwrap();
                }
                "foreign" => {
                    for name in ["ccting-own-3.db", "ccting-search-base-04.db", "ccting.db.bak", "ccting.search.db", "notes.txt"] {
                        fs::write(index.join(name), b"untouched").unwrap();
                    }
                    fs::create_dir(index.join("rebuild")).unwrap();
                    fs::write(index.join("rebuild/keep"), b"untouched").unwrap();
                    fs::write(index.join(".gitignore"), b"edited").unwrap();
                    fs::write(index.join("db.key"), b"remove").unwrap();
                    fs::write(index.join("ccting.db"), b"").unwrap();
                }
                "rebuild-subfolder" => {
                    fs::create_dir_all(index.join("rebuild/nested")).unwrap();
                    fs::write(index.join("rebuild/nested/ccting.db"), b"nested").unwrap();
                }
                "rebuild-foreign" => {
                    fs::create_dir(index.join("rebuild")).unwrap();
                    fs::write(index.join("rebuild/ccting.db"), &invalid_header).unwrap();
                    fs::write(index.join("rebuild/ccting.db-journal"), &journal).unwrap();
                    fs::write(index.join("db.key"), b"key").unwrap();
                }
                "rebuild-stray" | "rebuild-wal" => {
                    let rebuild = index.join("rebuild");
                    fs::create_dir(&rebuild).unwrap();
                    fs::write(rebuild.join("ccting.db"), b"").unwrap();
                    if label == "rebuild-stray" {
                        fs::write(rebuild.join("ccting.db-journal"), b"j").unwrap();
                        fs::write(rebuild.join("stray.txt"), b"stray").unwrap();
                    } else {
                        for name in ["ccting.db-wal", "ccting-search.db", "ccting-search-base-4.db-shm"] {
                            fs::write(rebuild.join(name), b"data").unwrap();
                        }
                    }
                }
                "held" => {
                    fs::create_dir(index.join("ccting.db")).unwrap();
                    fs::write(index.join("db.key"), b"key").unwrap();
                }
                "locks" => {
                    for name in ["writer.pid", "rebuild.pid"] {
                        fs::write(index.join(name), b"lock").unwrap();
                    }
                    fs::write(index.join("ccting.db"), b"").unwrap();
                }
                "requested" => {
                    fs::create_dir(root.join(".ccting")).unwrap();
                    fs::write(root.join(".ccting/keep"), b"sibling").unwrap();
                    fs::write(index.join("ccting.db"), b"").unwrap();
                }
                _ => {}
            }
        }
        let snapshot = || {
            let mut files: Vec<_> = fs::read_dir(&index).unwrap().map(|entry| {
                let entry = entry.unwrap();
                (entry.file_name(), fs::read(entry.path()).unwrap())
            }).collect();
            files.sort_by(|a, b| a.0.cmp(&b.0));
            files
        };
        let before = matches!(label, "plain-v0" | "plain-v7").then(&snapshot);
        let expected_paths: Vec<_> = expected.iter().map(|(name, _)| index.join(name)).collect();
        let kept = expected.into_iter().map(|(name, reason)| KeptEntry {
            path: if name.is_empty() { index.clone() } else { index.join(name) }, reason,
        }).collect();
        assert_eq!(remove_directory_in(&DiskEntryRemoval, &root, Some("idx")), RemovalReport {
            kept, unlinked: vec![], not_removed: vec![], failure: None,
        }, "{label}");
        assert_eq!(index.exists(), exists, "{label}");
        match label {
            "index-file" => assert_eq!(fs::read(&index).unwrap(), b"index file"),
            "foreign" => {
                for name in ["ccting-own-3.db", "ccting-search-base-04.db", "ccting.db.bak", "ccting.search.db", "notes.txt", "rebuild/keep"] {
                    assert_eq!(fs::read(index.join(name)).unwrap(), b"untouched", "{name}");
                }
                assert_eq!(fs::read(index.join(".gitignore")).unwrap(), b"edited");
                assert!(!index.join("db.key").exists());
                assert!(!index.join("ccting.db").exists());
            }
            "plain-v0" | "plain-v7" => assert_eq!(Some(snapshot()), before, "{label}: folder names and bytes"),
            "rebuild-stray" => {
                assert!(index.join("rebuild").is_dir());
                assert_eq!(fs::read(index.join("rebuild/stray.txt")).unwrap(), b"stray");
                assert_eq!(fs::read(index.join("rebuild/ccting.db")).unwrap(), b"");
                assert_eq!(fs::read(index.join("rebuild/ccting.db-journal")).unwrap(), b"j");
            }
            "rebuild-wal" => {
                assert!(index.join("rebuild").is_dir());
                assert_eq!(fs::read(index.join("rebuild/ccting.db")).unwrap(), b"");
                assert_eq!(fs::read(index.join("rebuild/ccting.db-wal")).unwrap(), b"data");
                assert!(!index.join("rebuild/ccting-search.db").exists());
                assert!(!index.join("rebuild/ccting-search-base-4.db-shm").exists());
            }
            "empty-store" => {
                assert_eq!(fs::read(index.join("ccting.db")).unwrap(), b"");
                assert_eq!(fs::read(index.join("ccting.db-wal")).unwrap(), b"side");
            }
            "dir-store-wal" | "missing-store-wal" => {
                assert_eq!(index.join("ccting.db").is_dir(), label == "dir-store-wal", "{label}");
                assert_eq!(fs::read(index.join("ccting.db-wal")).unwrap(), b"side", "{label}");
            }
            "rebuild-subfolder" => assert_eq!(fs::read(index.join("rebuild/nested/ccting.db")).unwrap(), b"nested"),
            "rebuild-foreign" => {
                assert_eq!(fs::read(index.join("rebuild/ccting.db")).unwrap(), invalid_header);
                assert_eq!(fs::read(index.join("rebuild/ccting.db-journal")).unwrap(), journal);
                assert_eq!(fs::read(index.join("db.key")).unwrap(), b"key");
            }
            "held" => assert_eq!(fs::read(index.join("db.key")).unwrap(), b"key"),
            "not-sqlite" | "keyless" | "keyed-journal" | "keyed-wal" => {
                let mut paths: Vec<_> = fs::read_dir(&index).unwrap().map(|entry| entry.unwrap().path()).collect();
                paths.sort();
                assert_eq!(paths, expected_paths, "{label}: folder entries");
                let bytes = if label == "not-sqlite" { &invalid_header } else { &keyless_bytes };
                assert_eq!(fs::read(index.join("ccting.db")).unwrap(), *bytes, "{label}");
                if label != "keyed-wal" { assert_eq!(fs::read(index.join("ccting.db-journal")).unwrap(), journal, "{label}"); }
                if label != "keyed-journal" { assert_eq!(fs::read(index.join("ccting.db-wal")).unwrap(), b"side", "{label}"); }
                if label != "keyless" { assert_eq!(fs::read(index.join("db.key")).unwrap(), b"key", "{label}"); }
            }
            "locks" => {
                for name in ["writer.pid", "rebuild.pid"] { assert_eq!(fs::read(index.join(name)).unwrap(), b"lock"); }
                assert!(!index.join("ccting.db").exists());
            }
            "requested" => assert_eq!(fs::read(root.join(".ccting/keep")).unwrap(), b"sibling"),
            _ => {}
        }
        if matches!(label, "missing" | "empty" | "ting") {
            assert_eq!(remove_directory_in(&DiskEntryRemoval, &root, Some("idx")), RemovalReport::default(), "{label}: second call");
            assert!(!index.exists(), "{label}: second call");
        }
    }
}

fn keyless_bytes() -> Vec<u8> {
    (0..4096u32).map(|i| (i * 31 + 7) as u8).collect()
}

fn journal_lookalike() -> Vec<u8> {
    let mut journal = vec![0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];
    journal.extend([0u8; 504]);
    journal
}

#[test]
fn remove_directory_in_keyed_probe_creates_nothing() {
    let dir = TempDir::new("keyed-bare");
    let root = dir.join("project");
    let index = root.join("idx");
    fs::create_dir_all(&index).unwrap();
    fs::write(index.join("ccting.db"), keyless_bytes()).unwrap();
    fs::write(index.join("db.key"), b"key").unwrap();
    fs::write(index.join("ccting-search.db"), b"side").unwrap();
    let report = remove_directory_in(&DiskEntryRemoval, &root, Some("idx"));
    assert_eq!(report, RemovalReport {
        kept: vec![
            KeptEntry { path: index.join("ccting.db"), reason: KeptReason::Foreign },
            KeptEntry { path: index.join("db.key"), reason: KeptReason::Foreign },
        ],
        unlinked: vec![], not_removed: vec![], failure: None,
    });
    let mut names: Vec<_> = fs::read_dir(&index).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    names.sort();
    assert_eq!(names, ["ccting.db", "db.key"]);
    assert_eq!(fs::read(index.join("ccting.db")).unwrap(), keyless_bytes());
    assert_eq!(fs::read(index.join("db.key")).unwrap(), b"key");
}

struct RecordingRemover {
    calls: RefCell<Vec<PathBuf>>,
    fail: Option<PathBuf>,
}

impl EntryRemoval for RecordingRemover {
    fn remove_file(&self, path: &Path) -> io::Result<()> {
        self.calls.borrow_mut().push(path.to_owned());
        if self.fail.as_deref() == Some(path) {
            return Err(io::Error::new(io::ErrorKind::PermissionDenied, "injected removal failure"));
        }
        fs::remove_file(path)
    }

    fn remove_dir(&self, path: &Path) -> io::Result<()> {
        self.calls.borrow_mut().push(path.to_owned());
        fs::remove_dir(path)
    }
}

#[test]
fn remove_directory_in_order_and_failure() {
    for fails in [false, true] {
        let dir = TempDir::new(if fails { "failure" } else { "order" });
        let root = dir.join("project");
        let index = root.join("idx");
        fs::create_dir_all(&index).unwrap();
        for name in ["ccting-search.db", "ccting.db.cold.shard", "ccting.db-shm", "db.key"] {
            fs::write(index.join(name), b"data").unwrap();
        }
        fs::write(index.join("ccting.db"), b"").unwrap();
        fs::write(index.join(".gitignore"), GITIGNORE_CONTENT).unwrap();
        if !fails {
            fs::create_dir(index.join("rebuild")).unwrap();
            fs::write(index.join("rebuild/ccting-search.db"), b"data").unwrap();
        }
        let remover = RecordingRemover { calls: RefCell::new(vec![]), fail: fails.then(|| index.join("ccting.db-shm")) };
        let report = remove_directory_in(&remover, &root, Some("idx"));
        let mut calls: Vec<_> = [".gitignore", "ccting-search.db", "ccting.db.cold.shard", "ccting.db-shm"].iter().map(|name| index.join(name)).collect();
        if fails {
            assert_eq!(report, RemovalReport {
                kept: vec![], unlinked: vec![],
                not_removed: vec![index.join("ccting.db"), index.join("ccting.db-shm"), index.join("db.key")],
                failure: Some(RemovalFailure { path: index.join("ccting.db-shm"), kind: io::ErrorKind::PermissionDenied, message: "injected removal failure".into() }),
            });
            for name in ["ccting.db-shm", "db.key"] { assert_eq!(fs::read(index.join(name)).unwrap(), b"data"); }
            assert_eq!(fs::read(index.join("ccting.db")).unwrap(), b"");
            for name in [".gitignore", "ccting-search.db", "ccting.db.cold.shard"] { assert!(!index.join(name).exists()); }
            assert!(index.is_dir());
        } else {
            calls.insert(3, index.join("rebuild/ccting-search.db"));
            calls.insert(4, index.join("rebuild"));
            calls.extend([index.join("ccting.db"), index.join("db.key"), index.clone()]);
            assert_eq!(report, RemovalReport::default());
            assert!(!index.exists());
        }
        assert_eq!(*remover.calls.borrow(), calls, "failure = {fails}");
    }
}

fn link_cases(link_file: fn(&Path, &Path), link_dir: fn(&Path, &Path)) {
    use KeptReason::{Foreign, KeyHeld, Link};
    for label in ["ting-links", "foreign-links", "rebuild-link", "rebuild-inner-links", "index-link", "dangling-index-link"] {
        let dir = TempDir::new(label);
        let root = dir.join("project");
        let index = root.join("idx");
        let target = dir.join("target");
        fs::create_dir_all(&root).unwrap();
        fs::create_dir(&target).unwrap();
        fs::write(target.join("ccting.db"), b"outside").unwrap();
        match label {
            "ting-links" => {
                fs::create_dir(&index).unwrap();
                link_file(&target.join("ccting.db"), &index.join("ccting-search.db"));
                link_dir(&dir.join("missing"), &index.join("ccting.db"));
                link_file(&target.join("ccting.db"), &index.join("writer.pid"));
            }
            "foreign-links" => {
                fs::create_dir(&index).unwrap();
                link_file(&target.join("ccting.db"), &index.join("foreign"));
                link_file(&target.join("ccting.db"), &index.join(".gitignore"));
                fs::create_dir(index.join("ccting.db")).unwrap();
                fs::write(index.join("db.key"), b"key").unwrap();
            }
            "rebuild-link" => {
                fs::create_dir(&index).unwrap();
                link_dir(&target, &index.join("rebuild"));
            }
            "rebuild-inner-links" => {
                fs::create_dir_all(index.join("rebuild")).unwrap();
                link_file(&target.join("ccting.db"), &index.join("rebuild/ccting-search.db"));
                link_file(&target.join("ccting.db"), &index.join("rebuild/other"));
            }
            "index-link" => link_dir(&target, &index),
            _ => link_dir(&dir.join("missing"), &index),
        }
        let (kept, unlinked) = match label {
            "ting-links" => (vec![], vec![index.join("ccting-search.db"), index.join("ccting.db"), index.join("writer.pid")]),
            "foreign-links" => (vec![
                KeptEntry { path: index.join(".gitignore"), reason: Link },
                KeptEntry { path: index.join("ccting.db"), reason: Foreign },
                KeptEntry { path: index.join("db.key"), reason: KeyHeld },
                KeptEntry { path: index.join("foreign"), reason: Link },
            ], vec![]),
            "rebuild-link" => (vec![], vec![index.join("rebuild")]),
            "rebuild-inner-links" => (
                vec![KeptEntry { path: index.join("rebuild/other"), reason: Link }],
                vec![index.join("rebuild/ccting-search.db")],
            ),
            _ => (vec![], vec![index.clone()]),
        };
        assert_eq!(remove_directory_in(&DiskEntryRemoval, &root, Some("idx")), RemovalReport { kept, unlinked, not_removed: vec![], failure: None }, "{label}");
        assert_eq!(fs::read(target.join("ccting.db")).unwrap(), b"outside", "{label}");
        if label == "foreign-links" {
            for name in [".gitignore", "foreign"] { assert!(fs::symlink_metadata(index.join(name)).unwrap().file_type().is_symlink()); }
            assert_eq!(fs::read(index.join("db.key")).unwrap(), b"key");
        } else if label == "rebuild-inner-links" {
            assert!(fs::symlink_metadata(index.join("rebuild/other")).unwrap().file_type().is_symlink());
            assert!(fs::symlink_metadata(index.join("rebuild/ccting-search.db")).is_err());
        } else {
            assert!(fs::symlink_metadata(&index).is_err(), "{label}");
        }
    }
}

#[cfg(unix)]
#[test]
fn remove_directory_in_links() {
    fn link(target: &Path, path: &Path) { std::os::unix::fs::symlink(target, path).unwrap(); }
    link_cases(link, link);
}

#[cfg(windows)]
#[test]
fn remove_directory_in_links() {
    fn file(target: &Path, path: &Path) { std::os::windows::fs::symlink_file(target, path).unwrap(); }
    fn dir(target: &Path, path: &Path) { std::os::windows::fs::symlink_dir(target, path).unwrap(); }
    link_cases(file, dir);
}

#[cfg(windows)]
#[test]
fn remove_directory_in_junction() {
    let dir = TempDir::new("junction");
    let root = dir.join("project");
    let index = root.join("idx");
    let target = dir.join("target");
    fs::create_dir_all(&root).unwrap();
    fs::create_dir(&target).unwrap();
    fs::write(target.join("ccting.db"), b"outside").unwrap();
    assert!(std::process::Command::new("cmd").args(["/C", "mklink", "/J"]).arg(&index).arg(&target).status().unwrap().success());
    assert_eq!(remove_directory_in(&DiskEntryRemoval, &root, Some("idx")), RemovalReport { kept: vec![], unlinked: vec![index.clone()], not_removed: vec![], failure: None });
    assert!(fs::symlink_metadata(&index).is_err());
    assert_eq!(fs::read(target.join("ccting.db")).unwrap(), b"outside");
}
