// codechi:test zit
//! What the probe answers for each kind of path, and that probing preserves a live writer's locks.

use super::probe_schema::probe_schema;
use super::schema_probe_result::SchemaProbeResult;
use crate::test_dir::TestDir;

#[test]
fn a_missing_file_or_a_directory_is_unknown_and_nothing_is_created() {
    let root = TestDir::new("probe-not-a-file");
    let missing = root.join("missing.db");
    assert_eq!(probe_schema(&missing), SchemaProbeResult::Unknown);
    assert!(!missing.exists());
    let nested = root.join("missing-parent/index.db");
    assert_eq!(probe_schema(&nested), SchemaProbeResult::Unknown);
    assert!(!root.join("missing-parent").exists());
    let folder = root.join("folder.db");
    std::fs::create_dir(&folder).unwrap();
    assert_eq!(probe_schema(&folder), SchemaProbeResult::Unknown);
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 1);
}

mod integration {
    use super::super::probe_schema::probe_schema;
    use super::super::schema_probe_result::SchemaProbeResult;
    use crate::schema::STORE_KIT_ID;
    use crate::schema::STORE_SCHEMA_VERSION;
    use crate::test_dir::TestDir;
    use rusqlite::Connection;

    #[test]
    fn zit_needs_rebuild_is_true_for_any_other_recorded_version() {
        use persistence_kit::Storage;

        const NEWER: i32 = STORE_SCHEMA_VERSION + 1;

        let root = TestDir::new("needs-rebuild-versions");
        let mut failures = Vec::new();
        for (version, expected) in [
            (9, true),
            (10, true),
            (11, true),
            (12, false),
            (NEWER, true),
            (0, false),
        ] {
            let path = root.join(&format!("{version}.db"));
            match version {
                9 | 10 | 11 | NEWER => {
                    let kit = crate::database::kit_storage(&path, 1.0).unwrap();
                    let mut schema = crate::schema::store_schema();
                    schema.version = version;
                    kit.open(&schema).unwrap();
                }
                12 => drop(crate::Store::open_writer(&path).unwrap()),
                0 => drop(Connection::open(&path).unwrap()),
                _ => unreachable!(),
            }
            let actual = crate::Store::needs_rebuild(&path);
            if actual != expected {
                failures.push((version, expected, actual));
            }
        }
        assert!(failures.is_empty(), "(version, expected, actual): {failures:?}");
    }

    #[test]
    fn zit_needs_rebuild_leaves_a_rollback_mode_file_in_rollback_mode() {
        use persistence_kit::Storage;

        let root = TestDir::new("needs-rebuild-rollback");
        let mut failures = Vec::new();
        for (version, expected) in [(9, true), (12, false)] {
            let path = root.join(&format!("{version}.db"));
            let wal = root.join(&format!("{version}.db-wal"));
            if version == 12 {
                drop(crate::Store::open_writer(&path).unwrap());
            } else {
                let kit = crate::database::kit_storage(&path, 1.0).unwrap();
                let mut schema = crate::schema::store_schema();
                schema.version = version;
                kit.open(&schema).unwrap();
            }
            Connection::open(&path)
                .unwrap()
                .execute_batch("PRAGMA journal_mode=DELETE")
                .unwrap();
            assert_eq!(std::fs::read(&path).unwrap()[18..20], [1, 1], "fixture {version}");
            assert!(!wal.exists(), "fixture {version}");
            let actual = crate::Store::needs_rebuild(&path);
            let header = std::fs::read(&path).unwrap()[18..20].to_vec();
            if actual != expected || header != [1, 1] || wal.exists() {
                failures.push((version, actual, header, wal.exists()));
            }
        }
        assert!(failures.is_empty(), "(version, needs_rebuild, header 18..20, -wal exists): {failures:?}");
    }

    #[test]
    fn zit_probe_schema_leaves_a_rollback_mode_file_in_rollback_mode() {
        let root = TestDir::new("probe-rollback");
        let mut failures = Vec::new();
        for (name, expected) in [
            ("store", SchemaProbeResult::Schema),
            ("tableless", SchemaProbeResult::NoSchema),
        ] {
            let path = root.join(&format!("{name}.db"));
            let wal = root.join(&format!("{name}.db-wal"));
            if name == "store" {
                drop(crate::Store::open_writer(&path).unwrap());
            }
            Connection::open(&path)
                .unwrap()
                .execute_batch("PRAGMA journal_mode=DELETE; CREATE TABLE fixture(x); DROP TABLE fixture;")
                .unwrap();
            assert_eq!(std::fs::read(&path).unwrap()[18..20], [1, 1], "fixture {name}");
            assert!(!wal.exists(), "fixture {name}");
            let actual = probe_schema(&path);
            let header = std::fs::read(&path).unwrap()[18..20].to_vec();
            if actual != expected || header != [1, 1] || wal.exists() {
                failures.push((name, actual, header, wal.exists()));
            }
        }
        assert!(failures.is_empty(), "(fixture, probe, header 18..20, -wal exists): {failures:?}");
    }

    #[test]
    fn zit_a_tableless_sqlite_file_is_no_schema() {
        let root = TestDir::new("probe-tableless");
        let path = root.join("fixture.db");
        Connection::open(&path)
            .unwrap()
            .execute_batch("CREATE TABLE fixture(x); DROP TABLE fixture;")
            .unwrap();
        assert_eq!(probe_schema(&path), SchemaProbeResult::NoSchema);
    }

    #[test]
    fn zit_a_store_and_a_store_recorded_at_a_newer_version_are_schema() {
        use crate::Store;
        use persistence_kit::BackendConfiguration;
        use persistence_kit::EstateConfiguration;
        use persistence_kit::RowKey;
        use persistence_kit::SchemaDeclaration;
        use persistence_kit::SqliteStorage;
        use persistence_kit::Storage;

        let root = TestDir::new("probe-store");
        let store = root.join("store.db");
        drop(Store::open_writer(&store).unwrap());
        assert_eq!(probe_schema(&store), SchemaProbeResult::Schema);
        let newer = root.join("newer.db");
        let backend = BackendConfiguration::Sqlite {
            path: newer.to_str().unwrap().to_string(),
            busy_timeout_secs: 1.0,
        };
        SqliteStorage::new(EstateConfiguration::new(RowKey::nil(), backend))
            .unwrap()
            .open(&SchemaDeclaration::new(
                STORE_KIT_ID,
                STORE_SCHEMA_VERSION + 1,
                vec![],
            ))
            .unwrap();
        assert_eq!(probe_schema(&newer), SchemaProbeResult::Schema);
    }

    // Known difference from the fork: the Kit refuses a symlinked path, so the probe cannot inspect it.
    #[cfg(unix)]
    #[test]
    fn zit_a_symlinked_path_is_unknown_whatever_it_points_to() {
        use crate::Store;

        let root = TestDir::new("probe-symlink");
        let schemaless = root.join("schemaless.db");
        Connection::open(&schemaless)
            .unwrap()
            .execute_batch("CREATE TABLE fixture(x); DROP TABLE fixture;")
            .unwrap();
        let store = root.join("store.db");
        drop(Store::open_writer(&store).unwrap());
        let link = root.join("link.db");
        for target in [&schemaless, &store] {
            std::os::unix::fs::symlink(target, &link).unwrap();
            assert_eq!(
                probe_schema(&link),
                SchemaProbeResult::Unknown,
                "{}",
                target.display()
            );
            std::fs::remove_file(&link).unwrap();
        }
    }

    #[cfg(unix)]
    #[test]
    fn zit_probing_all_public_predicates_preserves_a_live_store_writers_posix_lock() {
        use super::super::{
            database_path, has_foreign_db_file, has_key_refused_db_file, has_schemaless_db,
            is_initialized,
        };
        use crate::Store;
        use rusqlite::ErrorCode;
        use std::process::Command;
        use std::time::Duration;

        if let Some(path) = std::env::var_os("CCTING_LOCATION_LOCK_CHILD") {
            let connection = Connection::open(path).unwrap();
            connection.busy_timeout(Duration::ZERO).unwrap();
            // Exclusive WAL locking mode requires the database-file lock, not only a shm writer lock.
            let acquire = connection.execute_batch("PRAGMA locking_mode=EXCLUSIVE; BEGIN EXCLUSIVE");
            if std::env::var_os("CCTING_LOCATION_EXPECT_LOCKED").is_some() {
                let error = acquire.expect_err("the parent must still hold its database-file lock");
                assert!(matches!(
                    error.sqlite_error_code(),
                    Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked)
                ));
            } else {
                acquire.expect("the dropped parent writer must release its lock");
            }
            return;
        }

        let root = TestDir::new("probe-live-lock");
        let path = database_path(root.path());
        let live = Store::open_writer(&path).unwrap();
        let check_from_another_process = |locked: bool| {
            // The child runs only this test's inspection branch. output() waits and reaps it, and
            // closing a descriptor in that separate process cannot release the parent's POSIX locks.
            let mut child = Command::new(std::env::current_exe().unwrap());
            child.args(["--exact", "location::probe_schema_tests::integration::zit_probing_all_public_predicates_preserves_a_live_store_writers_posix_lock", "--nocapture"]);
            child.env("CCTING_LOCATION_LOCK_CHILD", &path);
            child.env_remove("CCTING_LOCATION_EXPECT_LOCKED");
            if locked {
                child.env("CCTING_LOCATION_EXPECT_LOCKED", "1");
            }
            let output = child.output().unwrap();
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert!(
                output.status.success(),
                "child stdout: {stdout}; stderr: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            assert!(
                stdout.contains("1 passed"),
                "the exact child test must run: {stdout}"
            );
        };
        check_from_another_process(true);
        assert!(is_initialized(root.path()));
        assert!(!has_schemaless_db(root.path()));
        assert!(!has_foreign_db_file(root.path()));
        assert!(!has_key_refused_db_file(root.path()));
        check_from_another_process(true);
        assert_eq!(live.counts().unwrap().nodes, 0);
        drop(live);
        check_from_another_process(false);
    }

    #[test]
    fn zit_nonempty_files_that_are_not_sqlite_are_not_sqlite() {
        let root = TestDir::new("probe-not-sqlite");
        let path = root.join("fixture.db");
        for bytes in [b"hello".to_vec(), vec![b'x'; 4096]] {
            std::fs::write(&path, &bytes).unwrap();
            assert_eq!(probe_schema(&path), SchemaProbeResult::NotSqlite);
        }
    }
}
