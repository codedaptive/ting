// codechi:test zit
#[cfg(windows)]
use std::ffi::OsString;
#[cfg(windows)]
use std::path::Path;

use persistence_kit::SqliteStorage;
#[cfg(windows)]
use persistence_kit::Storage;
use ::store::location::{registry_file_path, remove_database_files};
use ::store::registry::{PreparingGraph, Registry};
use ::store::{Store, StoreBatch};

use crate::kit_handle::{kit, shm_path};
use crate::rows::file;
use crate::temp_dir::TempDir;
#[cfg(not(windows))]
use crate::wal_heal::wal_len;

#[cfg_attr(not(windows), allow(dead_code))]
enum Stale {
    Registry(Registry),
    Index(Store),
    Kit(SqliteStorage),
}

#[cfg(windows)]
fn snapshot(path: &Path) -> (std::collections::BTreeSet<OsString>, Vec<u8>, Vec<u8>, u64) {
    let names = std::fs::read_dir(path.parent().unwrap()).unwrap()
        .map(|entry| entry.unwrap().file_name()).collect();
    let mut wal = OsString::from(path);
    wal.push("-wal");
    (names, std::fs::read(path).unwrap(), std::fs::read(wal).unwrap(),
        std::fs::metadata(shm_path(path)).unwrap().len())
}

fn write_file(writer: &Store, name: &str) {
    writer.write_batch(&StoreBatch {
        files: &[file(name, "h")],
        ..Default::default()
    }).unwrap();
}

fn prepare(registry: &Registry, commit: &str) {
    registry.prepare_graph(&PreparingGraph {
        repository: "repo".into(),
        branch: "main".into(),
        commit: commit.into(),
        parent: None,
        scope_digest: "scope".into(),
    }).unwrap();
}

#[test]
fn dropping_stale_handles_preserves_replacement() {
    for case in ["registry", "index file", "kit handle that read only page 1"] {
        let dir = TempDir::new("replaced-under-open-handle");
        let state = dir.join("state");
        let path = if case == "registry" { registry_file_path(&state) } else { dir.index() };
        let stale = if case == "registry" {
            let registry = Registry::open_rebuilding(&state, 100).unwrap();
            prepare(&registry, "old");
            assert_eq!(registry.read().unwrap().graphs.len(), 1, "{case}: stale read");
            Stale::Registry(registry)
        } else {
            let seed = Store::open_writer(&path).unwrap();
            write_file(&seed, "old.rs");
            drop(seed);
            if case == "index file" {
                let reader = Store::open_reader(&path).unwrap();
                assert!(reader.file_by_path("old.rs").unwrap().is_some(), "{case}: stale read");
                Stale::Index(reader)
            } else {
                assert!(!shm_path(&path).exists(), "{case}: clean close");
                let storage = kit(&path);
                assert!(shm_path(&path).exists(), "{case}: kit open entered WAL");
                Stale::Kit(storage)
            }
        };

        #[cfg(windows)]
        {
            let before = snapshot(&path);
            assert!(remove_database_files(&path).is_err(), "{case}: replacement must be refused");
            let after = snapshot(&path);
            assert_eq!(after.0, before.0, "{case}: folder entries unchanged");
            assert_eq!(after.1, before.1, "{case}: database bytes unchanged");
            assert_eq!(after.2, before.2, "{case}: WAL bytes unchanged");
            assert_eq!(after.3, before.3, "{case}: SHM length unchanged");
            match &stale {
                Stale::Registry(registry) => assert_eq!(registry.read().unwrap().graphs.len(), 1, "{case}: stale read"),
                Stale::Index(reader) => assert!(reader.file_by_path("old.rs").unwrap().is_some(), "{case}: stale read"),
                Stale::Kit(storage) => assert_eq!(storage.current_schema_version_for(::store::schema::STORE_KIT_ID).unwrap(), 15, "{case}: stale read"),
            }
        }
        #[cfg(not(windows))]
        {
            remove_database_files(&path).unwrap();
            if case == "registry" {
                let writer = Registry::open_rebuilding(&state, 200).unwrap();
                prepare(&writer, "c1");
                prepare(&writer, "c2");
                assert!(wal_len(&path) > 0, "{case}: WAL before stale close");
                drop(stale);
                assert!(wal_len(&path) > 0, "{case}: replacement WAL after stale close");
                assert!(shm_path(&path).exists(), "{case}: replacement SHM after stale close");
                let read = Registry::open(&state).unwrap().read().unwrap();
                let mut commits: Vec<_> = read.graphs.iter().map(|graph| graph.commit.as_str()).collect();
                commits.sort();
                assert_eq!(commits, ["c1", "c2"], "{case}: replacement commits only");
                assert!(persistence_kit::estate_migration::assert_integrity(&path, None).is_ok(), "{case}: integrity");
                drop(writer);
            } else {
                let writer = Store::open_writer(&path).unwrap();
                write_file(&writer, "a.rs");
                write_file(&writer, "b.rs");
                assert!(wal_len(&path) > 0, "{case}: WAL before stale close");
                drop(stale);
                assert!(wal_len(&path) > 0, "{case}: replacement WAL after stale close");
                assert!(shm_path(&path).exists(), "{case}: replacement SHM after stale close");
                let reader = Store::open_reader(&path).unwrap();
                assert_eq!(reader.file_by_path("a.rs").unwrap(), Some(file("a.rs", "h")), "{case}: first commit");
                assert_eq!(reader.file_by_path("b.rs").unwrap(), Some(file("b.rs", "h")), "{case}: second commit");
                assert_eq!(reader.file_by_path("old.rs").unwrap(), None, "{case}: no old file");
                assert!(persistence_kit::estate_migration::assert_integrity(&path, None).is_ok(), "{case}: integrity");
                drop(writer);
            }
        }
    }
}
