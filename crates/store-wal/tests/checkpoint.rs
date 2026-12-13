use persistence_kit::{
    IsolationLevel, Migration, SchemaDeclaration, SchemaOperation, SqliteStorage, Storage, StorageIntrospection,
};
use std::path::{Path, PathBuf};
use std::time::Duration;
use store_kit::kit_storage;
use store_wal::{storage_wal_bytes, truncate_wal, TruncateOutcome, WalHealThread};

const MIB: u64 = 1024 * 1024;

struct TempDir(PathBuf);

impl TempDir {
    fn new(label: &str) -> Self {
        let path = std::env::temp_dir().join(format!("store-wal-{label}-{}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Create a real WAL and leave free pages a VACUUM would reclaim.
fn grow(path: &Path) -> SqliteStorage {
    let storage = kit_storage(path, 2.0).unwrap();
    let sql = "CREATE TABLE junk(data BLOB); INSERT INTO junk VALUES(zeroblob(1310720));";
    let step = |from_version, sql: &str| Migration {
        from_version,
        to_version: from_version + 1,
        operations: vec![SchemaOperation::Custom { sqlite: Some(sql.into()), postgresql: None }],
    };
    let schema = SchemaDeclaration::new("wal.fixture", 3, vec![])
        .with_migrations(vec![step(1, sql), step(2, "DELETE FROM junk;")]);
    storage.open(&schema).unwrap();
    assert!(storage_wal_bytes(&storage) > MIB);
    storage
}

#[test]
fn truncates_a_wal_no_other_connection_holds() {
    if let Some(path) = std::env::var_os("CCTING_TRUNCATE_CHILD") {
        let _storage = grow(Path::new(&path));
        std::process::exit(86);
    }
    let dir = TempDir::new("alone");
    let path = dir.0.join("index.db");
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "truncates_a_wal_no_other_connection_holds"])
        .env("CCTING_TRUNCATE_CHILD", &path)
        .status()
        .unwrap();
    assert_eq!(status.code(), Some(86));
    let storage = kit_storage(&path, 2.0).unwrap();
    assert!(storage_wal_bytes(&storage) > MIB);
    assert_eq!(truncate_wal(&storage), TruncateOutcome::Checkpointed);
    // Check before the final close can delete the WAL.
    assert_eq!(std::fs::metadata(path.with_extension("db-wal")).unwrap().len(), 0);
}

#[test]
fn zit_never_vacuums() {
    let dir = TempDir::new("freelist");
    let path = dir.0.join("index.db");
    let holder = grow(&path);
    let pages = || {
        let stats = holder.stats(0).unwrap();
        (stats.freelist_page_count.unwrap(), stats.page_count.unwrap())
    };
    let before = pages();
    assert!(before.0 > 0);
    let storage = kit_storage(&path, 2.0).unwrap();
    assert_eq!(truncate_wal(&storage), TruncateOutcome::Checkpointed);
    assert_eq!(std::fs::metadata(path.with_extension("db-wal")).unwrap().len(), 0);
    assert_eq!(pages(), before);
}

#[test]
fn zit_concurrent_callers_share_one_pass() {
    let dir = TempDir::new("shared");
    let path = dir.0.join("index.db");
    let holder = grow(&path);
    let bytes = storage_wal_bytes(&holder);
    let mut workers = None;
    // BEGIN IMMEDIATE keeps the first checkpoint from completing until both callers have entered.
    holder
        .transaction(IsolationLevel::Serializable, &mut |_| {
            let first = WalHealThread::start(&path, MIB, bytes);
            std::thread::sleep(Duration::from_millis(100));
            // Simulate a stale size measurement. An independent pass would remeasure, see the WAL is
            // at its threshold and return an unhealed report. A waiter gets the first caller's report.
            let second = WalHealThread::start(&path, bytes, bytes + 1);
            std::thread::sleep(Duration::from_millis(100));
            workers = Some((first, second));
            Ok(())
        })
        .unwrap();
    let (first, second) = workers.unwrap();
    let report = first.join().unwrap();
    assert!(report.healed);
    assert_eq!(report.before_bytes, bytes);
    assert!(report.after_bytes <= MIB);
    assert_eq!(second.join().unwrap(), report);
}
