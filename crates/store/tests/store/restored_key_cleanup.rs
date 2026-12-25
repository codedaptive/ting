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
use store::identity::{graph_identity, GraphIdentityFields, IdentityRecord, OwnGeneration, OwnGenerationInputs};
use store::registry::{OwnLayerKey, Registry};
use store::{LayeredStore, Store, StoreBatch, StoreError};

use crate::temp_dir::TempDir;

#[test]
fn restored_key_cleanup() {
    if let Some(path) = std::env::var_os("CCTING_RESTORED_KEY_CHILD") {
        let label = std::env::var("CCTING_RESTORED_KEY_CASE").unwrap();
        let path = Path::new(&path);
        let root = std::env::var_os("CCTING_RESTORED_KEY_ROOT").unwrap();
        let root = Path::new(&root);
        if label == "prepare-generation" {
            let folder = path.parent().unwrap().parent().unwrap();
            let base = Store::open_writer(&root.join("base/ccting.db")).unwrap();
            let layer = LayeredStore::create(path, Box::new(base)).unwrap();
            let record = IdentityRecord::Own {
                generation: OwnGeneration { folder: folder.to_str().unwrap().into(), index_folder: ".ccting".into(), generation: 1 },
                inputs: OwnGenerationInputs { scope_digest: "scope".into(), outside_inputs_digest: "outside".into(), sparse_membership: None },
                layers_below: vec![],
            };
            layer.finish_index_job_recording(&StoreBatch::default(), &[], &[], &record, 1).unwrap();
            return;
        }
        if label == "keyless-generation" {
            let folder = path.parent().unwrap().parent().unwrap();
            let key = OwnLayerKey { folder: folder.to_str().unwrap().into(), index_folder: ".ccting".into() };
            let before = fs::read(path).unwrap();
            let registry = Registry::open_rebuilding(&root.join("state"), 100).unwrap();
            assert_eq!(registry.adopt_own_layer(&key, 200).unwrap(), None);
            assert_eq!(registry.read().unwrap().own_layers[0].current_generation, None);
            assert_eq!(fs::read(path).unwrap(), before);
            assert!(!path.parent().unwrap().join("db.key").exists());
            assert_eq!(registry.prepare_own_generation(&key, &[]).unwrap(), 2);
            assert!(!path.parent().unwrap().join("db.key").exists());
            return;
        }
        if label == "sealed-reader" {
            use std::os::unix::fs::PermissionsExt;

            let fields = GraphIdentityFields {
                store_format: store::schema::STORE_SCHEMA_VERSION,
                extraction_version: 28,
                repository: "repo".into(),
                commit: "commit".into(),
                scope_digest: "scope".into(),
                parent: None,
                outside_inputs_digest: "outside".into(),
            };
            let identity = graph_identity(&fields);
            let sealed = path.parent().unwrap().join(format!("{identity}.db"));
            let store = Store::open_writer(path).unwrap();
            store.finish_index_job_recording(&StoreBatch::default(), &[], &[], &IdentityRecord::Graph(fields), 1).unwrap();
            store.seal_graph_file(&sealed).unwrap();
            assert_eq!(fs::metadata(&sealed).unwrap().permissions().mode() & 0o777, 0o444);
            let reader = Store::open_graph_reader(path.parent().unwrap().parent().unwrap(), &identity).unwrap();
            assert_eq!(reader.schema_version().unwrap(), store::schema::STORE_SCHEMA_VERSION);
            assert!(reader.recorded_identity().unwrap().is_some());
            assert!(path.parent().unwrap().join("db.key").is_file());
            return;
        }
        if label == "layered-unreadable" {
            let base = Store::open_writer(&root.join("base/ccting.db")).unwrap();
            assert!(LayeredStore::open(path, Box::new(base)).is_err(), "{label}");
            assert!(!path.parent().unwrap().join("db.key").exists(), "{label}");
            return;
        }
        if label == "snapshot-unreadable" {
            let source = root.join("source/ccting.db");
            drop(Store::open_writer(&source).unwrap());
            let reader = Store::open_reader(&source).unwrap();
            let replacement = root.join("source/replacement");
            fs::write(&replacement, vec![b'x'; 4096]).unwrap();
            fs::rename(&replacement, &source).unwrap();
            assert!(reader.snapshot_graph(path).is_err(), "{label}");
            assert_eq!(fs::read(path).unwrap(), vec![b'x'; 4096], "{label}");
            assert!(!path.parent().unwrap().join("db.key").exists(), "{label}");
            return;
        }
        let result = if label == "keyless-reader" {
            Store::open_reader(path)
        } else if label == "busy" {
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
            "keyless-reader" => {
                assert!(matches!(error, StoreError::SchemaVersion { found: 0, .. }), "{label}");
                assert!(!path.parent().unwrap().join("db.key").exists(), "{label}");
            }
            "version" => assert!(matches!(error, StoreError::SchemaVersion { found, expected }
                if found == store::schema::STORE_SCHEMA_VERSION + 1 && expected == store::schema::STORE_SCHEMA_VERSION), "{label}"),
            _ => unreachable!(),
        }
        return;
    }

    for label in ["unreadable-key", "busy", "version", "layered-unreadable", "snapshot-unreadable", "keyless-reader", "sealed-reader", "keyless-generation"] {
        let dir = TempDir::new(label);
        let home = dir.join("home");
        let root = dir.join("work");
        let index = match label {
            "keyless-generation" => dir.join("folder/.ccting"),
            "sealed-reader" => dir.join("state/graphs"),
            _ => dir.join("index"),
        };
        let path = index.join(if label == "keyless-generation" { "ccting-own-1.db" } else { "ccting.db" });
        let key = index.join("db.key");
        fs::create_dir(&home).unwrap();
        fs::create_dir_all(&index).unwrap();
        let backup = InstallKeyBackup::Directory(home.join(".mootx01-key-backup"));
        create_install_key(&index, &backup).unwrap();
        let original_key = fs::read(&key).unwrap();
        let run_child = |case: &str| {
            let output = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "restored_key_cleanup::restored_key_cleanup", "--nocapture"])
                .env("HOME", &home)
                .env("CCTING_RESTORED_KEY_CHILD", &path)
                .env("CCTING_RESTORED_KEY_CASE", case)
                .env("CCTING_RESTORED_KEY_ROOT", &root)
                .output().unwrap();
            assert!(output.status.success(), "{case}: stdout: {}; stderr: {}",
                String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
            assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"), "{case}: child test did not run");
        };
        if matches!(label, "unreadable-key" | "layered-unreadable") {
            fs::write(&path, vec![b'x'; 4096]).unwrap();
        } else if label == "keyless-generation" {
            run_child("prepare-generation");
            assert_ne!(&fs::read(&path).unwrap()[..16], b"SQLite format 3\0", "{label}");
        } else if label == "snapshot-unreadable" {
            assert!(!path.exists(), "{label}");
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
        if label != "sealed-reader" {
            fs::remove_file(&key).unwrap();
        }
        run_child(label);
        if matches!(label, "unreadable-key" | "layered-unreadable" | "snapshot-unreadable") {
            assert!(!key.exists(), "{label}");
            assert_eq!(fs::read(&path).unwrap(), vec![b'x'; 4096], "{label}");
        } else if matches!(label, "keyless-reader" | "keyless-generation") {
            assert!(!key.exists(), "{label}");
            assert!(path.is_file(), "{label}");
        } else {
            assert_eq!(fs::read(&key).unwrap(), original_key, "{label}: key was not kept");
        }
        drop(lock);
    }
}
