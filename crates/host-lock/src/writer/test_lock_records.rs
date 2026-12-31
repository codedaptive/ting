//! Writer-lock records and identities for the `_at_path` tests.

use super::{IndexIdentity, WriterLockInfo};
use std::path::Path;

pub(super) fn record(pid: u32) -> WriterLockInfo {
    WriterLockInfo {
        pid,
        mode: "builder".into(),
        started_at: 1,
        state_dir: None,
        ready: None,
        root: None,
        dir_id: None,
        db_id: None,
        pid_start: None,
    }
}

/// Writes `info` as JSON at `pid_path`, creating its folder.
pub(super) fn put(pid_path: &Path, info: &WriterLockInfo) {
    std::fs::create_dir_all(pid_path.parent().unwrap()).unwrap();
    std::fs::write(pid_path, serde_json::to_string(info).unwrap()).unwrap();
}

/// A one-link index identity with these `dev:ino` strings.
pub(super) fn identity(dir: &str, db: &str) -> Option<IndexIdentity> {
    Some(IndexIdentity {
        dir_id: dir.into(),
        db_id: db.into(),
        db_links: 1,
    })
}

/// The named index folder `sel` under `root` with its database written, and `alias/sel` a symlink to it;
/// returns the database path. Unix only, as every test that uses it is: a Windows symlink needs a privilege a test
/// cannot count on, so there is no Windows form.
#[cfg(unix)]
pub(super) fn named_folder_alias(root: &Path, alias: &Path) -> std::path::PathBuf {
    let db = ::store::location::database_path_in(root, Some("sel"));
    std::fs::create_dir_all(root.join("sel")).unwrap();
    std::fs::write(&db, "selected db").unwrap();
    std::fs::create_dir_all(alias).unwrap();
    std::os::unix::fs::symlink(root.join("sel"), alias.join("sel")).unwrap();
    db
}

#[cfg(unix)]
pub(super) fn alias_holder(alias: &Path, pid: u32) -> WriterLockInfo {
    WriterLockInfo {
        root: Some(std::fs::canonicalize(alias).unwrap().to_str().unwrap().into()),
        dir_id: Some("9:9".into()),
        db_id: Some("9:8".into()),
        state_dir: None,
        ..record(pid)
    }
}
