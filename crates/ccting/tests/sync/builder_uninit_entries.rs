// codechi:test zit
use std::path::Path;

use ::builder::{IndexRemoval, KeptIndexEntry, KeptIndexReason};
use ::store::{location::database_path, schema::STORE_KIT_ID, Store};

use crate::builder_process_support::{client_options, index, BUILDER_NO_WATCH, LIMIT};
use crate::support::{git, temp_tree, write};
use crate::test_client::TestClient;

fn client(state: &Path) -> TestClient {
    let mut options = client_options(state, LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    TestClient::start(options)
}

fn entry_names(folder: &Path) -> Vec<std::ffi::OsString> {
    let mut names: Vec<_> = std::fs::read_dir(folder).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    names.sort();
    names
}

#[test]
fn zit_uninit_leaves_an_ancestor_index_untouched() {
    let tree = temp_tree("uninit-ancestor");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn ancestor() {}\n");
    git(&repo, &["init", "-q"]);
    index(&repo);
    let nested = repo.join("nested");
    write(&nested, "src/b.rs", "pub fn nested() {}\n");
    git(&nested, &["init", "-q"]);
    index(&nested);
    let folder = repo.join(".ccting");
    let db = database_path(&repo);
    let entries = || {
        let mut names: Vec<_> = std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().file_name()).collect();
        names.sort();
        names
    };
    let before_entries = entries();
    let before_bytes = std::fs::read(&db).unwrap();
    let before_mtime = std::fs::metadata(&db).unwrap().modified().unwrap();
    let guard = client(&tree.root.join("state"));

    let answer = guard.client.as_ref().unwrap().remove_index_entries_in(nested.to_str().unwrap(), None).unwrap();
    assert_eq!(answer, IndexRemoval { removed: true, kept: vec![], unlinked: vec![] });
    assert!(!nested.join(".ccting").exists());
    assert_eq!(entries(), before_entries);
    assert_eq!(std::fs::read(&db).unwrap(), before_bytes);
    assert_eq!(std::fs::metadata(&db).unwrap().modified().unwrap(), before_mtime);
}

#[test]
fn zit_uninit_keeps_and_names_a_foreign_entry() {
    let tree = temp_tree("uninit-foreign-entry");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    write(&repo, ".ccting/notes.txt", "mine");
    let notes = std::fs::canonicalize(repo.join(".ccting/notes.txt")).unwrap();
    let guard = client(&tree.root.join("state"));

    let answer = guard.client.as_ref().unwrap().remove_index_entries_in(repo.to_str().unwrap(), None).unwrap();
    assert_eq!(answer, IndexRemoval {
        removed: true,
        kept: vec![KeptIndexEntry { path: notes.to_str().unwrap().into(), reason: KeptIndexReason::Foreign }],
        unlinked: vec![],
    });
    assert_eq!(std::fs::read_to_string(notes).unwrap(), "mine");
    assert!(!database_path(&repo).exists());
    assert!(repo.join(".ccting").is_dir());
}

#[test]
fn zit_uninit_keeps_a_foreign_file_in_rebuild() {
    let tree = temp_tree("uninit-foreign-rebuild");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    write(&repo, ".ccting/rebuild/notes.txt", "foreign");
    write(&repo, ".ccting/rebuild/ccting.db", "not a ting store");
    let notes = std::fs::canonicalize(repo.join(".ccting/rebuild/notes.txt")).unwrap();
    let scratch_db = std::fs::canonicalize(repo.join(".ccting/rebuild/ccting.db")).unwrap();
    let guard = client(&tree.root.join("state"));

    let answer = guard.client.as_ref().unwrap().remove_index_entries_in(repo.to_str().unwrap(), None).unwrap();
    assert_eq!(answer, IndexRemoval {
        removed: true,
        kept: vec![
            KeptIndexEntry { path: scratch_db.to_str().unwrap().into(), reason: KeptIndexReason::Foreign },
            KeptIndexEntry { path: notes.to_str().unwrap().into(), reason: KeptIndexReason::Foreign },
        ],
        unlinked: vec![],
    });
    assert_eq!(std::fs::read_to_string(notes).unwrap(), "foreign");
    assert_eq!(std::fs::read(scratch_db).unwrap(), b"not a ting store");
    assert!(repo.join(".ccting/rebuild").is_dir());
}

#[test]
fn zit_uninit_removes_an_empty_ting_named_file_in_rebuild() {
    let tree = temp_tree("uninit-empty-rebuild-store");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    write(&repo, ".ccting/rebuild/notes.txt", "foreign");
    write(&repo, ".ccting/rebuild/ccting.db", "");
    let notes = std::fs::canonicalize(repo.join(".ccting/rebuild/notes.txt")).unwrap();
    let guard = client(&tree.root.join("state"));

    let answer = guard.client.as_ref().unwrap().remove_index_entries_in(repo.to_str().unwrap(), None).unwrap();
    assert_eq!(answer, IndexRemoval {
        removed: true,
        kept: vec![KeptIndexEntry { path: notes.to_str().unwrap().into(), reason: KeptIndexReason::Foreign }],
        unlinked: vec![],
    });
    assert!(!repo.join(".ccting/rebuild/ccting.db").exists());
    assert_eq!(std::fs::read_to_string(notes).unwrap(), "foreign");
    assert!(repo.join(".ccting/rebuild").is_dir());
}

#[test]
fn zit_uninit_keeps_a_non_ting_store_beside_a_ting_index() {
    for scratch in [false, true] {
        let tree = temp_tree(&format!("uninit-foreign-beside-{scratch}"));
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        index(&repo);
        let folder = repo.join(".ccting");
        let foreign = if scratch {
            let rebuild = folder.join("rebuild");
            std::fs::create_dir(&rebuild).unwrap();
            let path = rebuild.join("ccting.db");
            std::fs::write(&path, vec![b'x'; 100]).unwrap();
            path
        } else {
            let path = folder.join("ccting-own-3.db");
            {
                let connection = rusqlite::Connection::open(&path).unwrap();
                connection.execute_batch("CREATE TABLE foreign_data (value TEXT); PRAGMA user_version = 7;").unwrap();
            }
            path
        };
        let before = std::fs::read(&foreign).unwrap();
        let guard = client(&tree.root.join("state"));
        let answer = guard.client.as_ref().unwrap().remove_index_entries_in(repo.to_str().unwrap(), None).unwrap();
        assert!(answer.removed, "scratch {scratch}: {answer:?}");
        assert!(answer.kept.contains(&KeptIndexEntry {
            path: foreign.to_str().unwrap().into(),
            reason: KeptIndexReason::Foreign,
        }), "scratch {scratch}: {answer:?}");
        assert_eq!(std::fs::read(&foreign).unwrap(), before, "scratch {scratch}");
        assert!(!database_path(&repo).exists(), "scratch {scratch}");
    }
}

#[test]
fn zit_uninit_beside_build_keeps_a_foreign_rebuild_file() {
    let tree = temp_tree("uninit-beside-foreign");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let db = database_path(&repo);
    let connection = rusqlite::Connection::open(&db).unwrap();
    assert_eq!(connection.execute(
        "UPDATE \"_storagekit_migrations\" SET \"version\" = ?1 WHERE \"kit_id\" = ?2",
        rusqlite::params![10, STORE_KIT_ID],
    ).unwrap(), 1);
    drop(connection);
    write(&repo, ".ccting/rebuild/notes.txt", "foreign");
    write(&repo, ".ccting/notes.txt", "mine");
    let guard = client(&tree.root.join("state"));

    let answer = guard.client.as_ref().unwrap().index_in(repo.to_str().unwrap(), None, false).unwrap();
    assert!(answer.success, "{answer:?}");
    assert_eq!(std::fs::read_to_string(repo.join(".ccting/rebuild/notes.txt")).unwrap(), "foreign");
    assert_eq!(std::fs::read_to_string(repo.join(".ccting/notes.txt")).unwrap(), "mine");
    let store = Store::open_reader(&db).unwrap();
    assert!(store.file_by_path("src/a.rs").unwrap().is_some());
}

macro_rules! empty_store_removal_case {
    ($name:ident, $foreign:expr) => {
        mod $name {
            use super::*;

            #[test]
            fn zit_uninit_removes_an_empty_store_at_the_index_path() {
                let tree = temp_tree(&format!("uninit-empty-store-{}", stringify!($name)));
                let repo = tree.root.join("repo");
                write(&repo, ".ccting/ccting.db", "");
                let foreign = repo.join(".ccting/ccting-own-3.db");
                let kept = if $foreign {
                    std::fs::write(&foreign, vec![b'x'; 100]).unwrap();
                    let path = std::fs::canonicalize(&foreign).unwrap();
                    vec![KeptIndexEntry { path: path.to_str().unwrap().into(), reason: KeptIndexReason::Foreign }]
                } else {
                    vec![]
                };
                let guard = client(&tree.root.join("state"));
                let answer = guard.client.as_ref().unwrap().remove_index_entries_in(repo.to_str().unwrap(), None).unwrap();
                assert_eq!(answer, IndexRemoval { removed: true, kept, unlinked: vec![] });
                assert!(!database_path(&repo).exists());
                if $foreign {
                    assert_eq!(std::fs::read(&foreign).unwrap(), vec![b'x'; 100]);
                    assert!(repo.join(".ccting").is_dir());
                } else {
                    assert!(!repo.join(".ccting").exists());
                }
            }
        }
    };
}
empty_store_removal_case!(alone, false);
empty_store_removal_case!(beside_a_foreign_store, true);

#[test]
fn zit_uninit_never_deletes_a_foreign_ccting_db() {
    let tree = temp_tree("uninit-foreign-db");
    let repo = tree.root.join("repo");
    write(&repo, ".ccting/ccting.db", &"x".repeat(100));
    let db = std::fs::canonicalize(database_path(&repo)).unwrap();
    let guard = client(&tree.root.join("state"));

    let removal = guard.client.as_ref().unwrap().remove_index_entries_in(repo.to_str().unwrap(), None).unwrap();
    assert!(!removal.removed, "{removal:?}");
    assert_eq!(std::fs::read(&db).unwrap(), vec![b'x'; 100]);
    assert!(removal.kept.contains(&KeptIndexEntry {
        path: db.to_str().unwrap().into(),
        reason: KeptIndexReason::Foreign,
    }), "{removal:?}");
}

#[test]
fn zit_uninit_keeps_a_sqlite_file_without_a_ting_record() {
    for version in [0, 7] {
        let tree = temp_tree(&format!("uninit-foreign-sqlite-{version}"));
        let repo = tree.root.join("repo");
        write(&repo, "src/a.rs", "pub fn a() {}\n");
        let db = database_path(&repo);
        let folder = db.parent().unwrap();
        std::fs::create_dir_all(folder).unwrap();
        {
            let connection = rusqlite::Connection::open(&db).unwrap();
            connection.execute_batch(&format!("CREATE TABLE foreign_data (value TEXT); PRAGMA user_version = {version};")).unwrap();
        }
        let db = std::fs::canonicalize(&db).unwrap();
        let before_bytes = std::fs::read(&db).unwrap();
        let before_names = entry_names(folder);
        let guard = client(&tree.root.join("state"));
        let answer = guard.client.as_ref().unwrap().remove_index_entries_in(repo.to_str().unwrap(), None).unwrap();
        assert_eq!(answer, IndexRemoval {
            removed: false,
            kept: vec![KeptIndexEntry { path: db.to_str().unwrap().into(), reason: KeptIndexReason::Foreign }],
            unlinked: vec![],
        }, "user_version {version}");
        assert_eq!(std::fs::read(&db).unwrap(), before_bytes, "user_version {version}");
        assert_eq!(entry_names(folder), before_names, "user_version {version}");
    }
}

#[test]
fn zit_uninit_keeps_a_store_with_a_wal_beside_it() {
    let tree = temp_tree("uninit-store-with-wal");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let db = database_path(&repo);
    let folder = db.parent().unwrap();
    let wal = folder.join("ccting.db-wal");
    let key = folder.join("db.key");
    let before_db = std::fs::read(&db).unwrap();
    std::fs::write(&db, &before_db).unwrap();
    std::fs::write(&wal, b"pending wal").unwrap();
    std::fs::write(&key, [2u8; 32]).unwrap();
    let before_wal = std::fs::read(&wal).unwrap();
    let before_key = std::fs::read(&key).unwrap();
    let guard = client(&tree.root.join("state"));
    let answer = guard.client.as_ref().unwrap().remove_index_entries_in(repo.to_str().unwrap(), None).unwrap();
    assert!(!answer.removed, "{answer:?}");
    let kept_db = KeptIndexEntry { path: db.to_str().unwrap().into(), reason: KeptIndexReason::Foreign };
    assert!(answer.kept.contains(&kept_db), "{answer:?}");
    assert_eq!(std::fs::read(&db).unwrap(), before_db);
    assert_eq!(std::fs::read(&wal).unwrap(), before_wal);
    assert_eq!(std::fs::read(&key).unwrap(), before_key);
}

#[cfg(unix)]
#[test]
fn zit_uninit_keeps_an_unclassifiable_store_unchanged() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    struct RestorePermissions(PathBuf, fs::Permissions);
    impl Drop for RestorePermissions {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, self.1.clone());
        }
    }

    let tree = temp_tree("uninit-unknown-store");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    index(&repo);
    let db = database_path(&repo);
    fs::write(&db, vec![b'x'; 100]).unwrap();
    let before_bytes = fs::read(&db).unwrap();
    let restore = RestorePermissions(db.clone(), fs::metadata(&db).unwrap().permissions());
    fs::set_permissions(&db, fs::Permissions::from_mode(0o000)).unwrap();
    if fs::File::open(&db).is_ok() {
        eprintln!("skipped: ccting.db stays readable");
        drop(restore);
        return;
    }
    let guard = client(&tree.root.join("state"));
    let answer = guard.client.as_ref().unwrap().remove_index_entries_in(repo.to_str().unwrap(), None);
    drop(restore);
    let answer = answer.unwrap();
    assert!(!answer.removed, "{answer:?}");
    assert!(answer.kept.contains(&KeptIndexEntry {
        path: db.to_str().unwrap().into(),
        reason: KeptIndexReason::Foreign,
    }), "{answer:?}");
    assert_eq!(fs::read(&db).unwrap(), before_bytes);
}

#[cfg(unix)]
#[test]
fn zit_uninit_write_job_removes_a_restored_key_that_does_not_read_the_file() {
    use std::io::Write;
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};

    let tree = temp_tree("uninit-wrong-restored-key");
    let repo = tree.root.join("repo");
    write(&repo, "src/a.rs", "pub fn a() {}\n");
    let db = database_path(&repo);
    let folder = db.parent().unwrap();
    std::fs::create_dir_all(folder).unwrap();
    {
        let connection = rusqlite::Connection::open(&db).unwrap();
        connection.execute_batch(&format!(
            "PRAGMA key = \"x'{}'\"; CREATE TABLE foreign_data (value TEXT); INSERT INTO foreign_data VALUES ('foreign');",
            "01".repeat(32),
        )).unwrap();
    }
    let before = std::fs::read(&db).unwrap();
    assert!(before.len() >= 100);
    assert_ne!(&before[..16], b"SQLite format 3\0");
    assert!(!folder.join("db.key").exists());

    let home = tree.root.join("home");
    let backup = home.join(".mootx01-key-backup");
    std::fs::create_dir_all(&backup).unwrap();
    std::fs::set_permissions(&backup, std::fs::Permissions::from_mode(0o700)).unwrap();
    let directory = folder.to_str().unwrap();
    let mut hash = 0xcbf29ce484222325u64;
    for byte in directory.bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
    let mut record = std::fs::OpenOptions::new().write(true).create_new(true).mode(0o600)
        .open(backup.join(format!("{hash:016x}"))).unwrap();
    record.write_all(&[2u8; 32]).unwrap();
    record.write_all(directory.as_bytes()).unwrap();
    drop(record);

    let mut options = client_options(&tree.root.join("state"), LIMIT);
    options.envs.push((BUILDER_NO_WATCH.into(), "1".into()));
    options.envs.push(("HOME".into(), home.into_os_string()));
    let guard = TestClient::start(options);
    match guard.client.as_ref().unwrap().init(repo.to_str().unwrap()) {
        Err(::watch_sync::WatchSyncError::Failed(message)
            | ::watch_sync::WatchSyncError::LockUnavailable(message)
            | ::watch_sync::WatchSyncError::NotHeld(message)) => {
            assert!(message.contains(db.to_str().unwrap()), "{message}");
        }
        other => panic!("expected a foreign-file refusal, got {other:?}"),
    }
    assert_eq!(std::fs::read(&db).unwrap(), before);
    assert!(!folder.join("db.key").exists());
}

#[cfg(unix)]
#[test]
fn zit_open_layer_base_never_restores_db_key() {
    use std::fs;
    use std::process::Command;

    if let Ok(phase) = std::env::var("CCTING_OPEN_LAYER_BASE_TEST_PHASE") {
        let root = std::path::PathBuf::from(std::env::var_os("CCTING_OPEN_LAYER_BASE_TEST_ROOT").unwrap());
        let state = std::path::PathBuf::from(std::env::var_os("CCTING_OPEN_LAYER_BASE_TEST_STATE").unwrap());
        let db = database_path(&root);
        let key = db.parent().unwrap().join("db.key");
        match phase.as_str() {
            "prepare" => {
                fs::create_dir_all(db.parent().unwrap()).unwrap();
                fs::write(&key, [1u8; 32]).unwrap();
                Store::open_writer(&db).unwrap().close().unwrap();
                let bytes = fs::read(&db).unwrap();
                assert!(bytes.len() >= 100);
                assert_ne!(&bytes[..16], b"SQLite format 3\0");
                fs::remove_file(&key).unwrap();
                let writer = Store::open_writer(&db).unwrap();
                assert!(key.exists());
                writer.close().unwrap();
                fs::remove_file(&key).unwrap();
            }
            "probe" => {
                assert!(::builder::open_layer_base(&state, &root, None).is_err());
                assert!(!key.exists());
            }
            other => panic!("unexpected child phase {other}"),
        }
        println!("open-layer-base-child-{phase}");
        return;
    }

    let tree = temp_tree("open-layer-base-no-key-restore");
    let root = tree.root.join("keyed");
    let state = tree.root.join("state");
    let home = tree.root.join("home");
    fs::create_dir_all(&home).unwrap();
    write(&root, "src/a.rs", "pub fn a() {}\n");
    let db = database_path(&root);
    let key = db.parent().unwrap().join("db.key");
    let mut before = None;
    for phase in ["prepare", "probe"] {
        if phase == "probe" {
            before = Some(fs::read(&db).unwrap());
            assert!(!key.exists());
        }
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "builder_uninit_entries::zit_open_layer_base_never_restores_db_key", "--nocapture"])
            .env("HOME", &home)
            .env("CCTING_OPEN_LAYER_BASE_TEST_PHASE", phase)
            .env("CCTING_OPEN_LAYER_BASE_TEST_ROOT", &root)
            .env("CCTING_OPEN_LAYER_BASE_TEST_STATE", &state)
            .output().unwrap();
        assert!(output.status.success(), "{phase}: {}", String::from_utf8_lossy(&output.stderr));
        assert!(String::from_utf8_lossy(&output.stdout).contains(&format!("open-layer-base-child-{phase}")));
    }
    assert_eq!(Some(fs::read(&db).unwrap()), before);
    assert!(!key.exists());

    let plain = tree.root.join("plaintext");
    write(&plain, "src/a.rs", "pub fn a() {}\n");
    index(&plain);
    assert!(::builder::open_layer_base(&state, &plain, None).is_ok());
}
