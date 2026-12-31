// codechi:test rit
use super::test_project::project;
use ::store::location::DEFAULT_INDEX_DIR;
use super::try_acquire_writer_lock_at_path;
#[cfg(unix)]
use super::read_index_identity_at_database;
use super::{IndexIdentity, WriterAcquire, WriterLockInfo};
use ::shared::test_pids::dead_pid;
#[cfg(unix)]
use std::os::unix::{fs::symlink, process::parent_id};
use std::path::Path;

fn record(pid: u32) -> WriterLockInfo {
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

fn put(pid_path: &Path, info: &WriterLockInfo) {
    std::fs::create_dir_all(pid_path.parent().unwrap()).unwrap();
    std::fs::write(pid_path, serde_json::to_string(info).unwrap()).unwrap();
}

fn identity(dir: &str, db: &str) -> Option<IndexIdentity> {
    Some(IndexIdentity {
        dir_id: dir.into(),
        db_id: db.into(),
        db_links: 1,
    })
}

#[test]
fn selected_db_takes_the_given_pid_path_and_stamps_the_supplied_identity() {
    let (_tmp, root) = project("selected-acquire-path", "p");
    let pid_path = root.join("data/writer.pid");
    let WriterAcquire::Acquired {
        pid_path: taken_at,
        info,
    } = try_acquire_writer_lock_at_path(&root, &pid_path, "builder", || identity("11:12", "11:13"))
        .unwrap()
    else {
        panic!("not acquired");
    };
    assert_eq!(taken_at, pid_path);
    assert_eq!(info.pid, std::process::id());
    assert_eq!(info.dir_id.as_deref(), Some("11:12"));
    assert_eq!(info.db_id.as_deref(), Some("11:13"));
    assert_eq!(
        info.root.as_deref(),
        std::fs::canonicalize(&root).unwrap().to_str()
    );
    let on_disk: WriterLockInfo =
        serde_json::from_str(&std::fs::read_to_string(&pid_path).unwrap()).unwrap();
    assert_eq!(on_disk, info);
    assert!(!root.join(DEFAULT_INDEX_DIR).join("writer.pid").exists());
    assert!(matches!(
        try_acquire_writer_lock_at_path(&root, &pid_path, "builder", || None).unwrap(),
        WriterAcquire::Acquired { .. }
    ));
}

#[test]
fn selected_db_keeps_a_live_holder_at_the_given_path() {
    let (_tmp, root) = project("selected-acquire-live", "p");
    let pid_path = root.join("data/writer.pid");
    put(&pid_path, &record(1));
    let before = std::fs::read_to_string(&pid_path).unwrap();
    let taken = try_acquire_writer_lock_at_path(&root, &pid_path, "seed", || None).unwrap();
    assert!(matches!(
        taken,
        WriterAcquire::Taken { existing: Some(ref e), pid_path: ref p } if e.pid == 1 && *p == pid_path
    ));
    assert_eq!(std::fs::read_to_string(&pid_path).unwrap(), before);
}

#[test]
fn selected_db_replaces_a_dead_or_reused_holder_at_the_given_path() {
    let (_tmp, root) = project("selected-acquire-stale", "p");
    let pid_path = root.join("data/writer.pid");
    let reused = WriterLockInfo {
        pid_start: Some("another start".into()),
        ..record(1)
    };
    for stale in [record(dead_pid()), reused] {
        put(&pid_path, &stale);
        let WriterAcquire::Acquired { info, .. } =
            try_acquire_writer_lock_at_path(&root, &pid_path, "seed", || None).unwrap()
        else {
            panic!("stale holder was not replaced");
        };
        assert_eq!(info.pid, std::process::id());
        std::fs::remove_file(&pid_path).unwrap();
    }
}

#[test]
fn selected_db_takes_over_a_copied_holder_only_when_the_selected_identity_differs() {
    let (_tmp, root) = project("selected-acquire-copied", "p");
    let pid_path = root.join("data/writer.pid");
    let copied = WriterLockInfo {
        root: Some("/elsewhere".into()),
        dir_id: Some("9:9".into()),
        db_id: Some("9:8".into()),
        ..record(1)
    };
    put(&pid_path, &copied);
    assert!(matches!(
        try_acquire_writer_lock_at_path(&root, &pid_path, "seed", || identity("11:12", "11:13"))
            .unwrap(),
        WriterAcquire::Acquired { .. }
    ));
    put(&pid_path, &copied);
    assert!(matches!(
        try_acquire_writer_lock_at_path(&root, &pid_path, "seed", || None).unwrap(),
        WriterAcquire::Taken { .. }
    ));
    put(&pid_path, &copied);
    assert!(matches!(
        try_acquire_writer_lock_at_path(&root, &pid_path, "seed", || identity("9:9", "9:8"))
            .unwrap(),
        WriterAcquire::Taken { .. }
    ));
}

#[cfg(unix)]
#[test]
fn fork_delta_selected_acquisition_keeps_a_live_alias_holder_but_replaces_an_independent_copy() {
    let (tmp, root) = project("fork-delta-selected-acquire", "p");
    let db_path = root.join("sel/index.db");
    let pid_path = root.join("sel/writer.pid");
    std::fs::create_dir(root.join("sel")).unwrap();
    std::fs::write(&db_path, "selected db").unwrap();
    let current = read_index_identity_at_database(&db_path).unwrap();
    assert_eq!(current.db_links, 1);
    assert_ne!(current.dir_id, "9:9");
    assert_ne!(current.db_id, "9:8");
    let alias = tmp.join("alias");
    std::fs::create_dir(&alias).unwrap();
    symlink(root.join("sel"), alias.join(DEFAULT_INDEX_DIR)).unwrap();
    let pid = parent_id();
    assert_ne!(pid, std::process::id());
    let mut holder = WriterLockInfo {
        root: Some(std::fs::canonicalize(&alias).unwrap().to_str().unwrap().into()),
        dir_id: Some("9:9".into()),
        db_id: Some("9:8".into()),
        ..record(pid)
    };
    put(&pid_path, &holder);
    let before = std::fs::read(&pid_path).unwrap();
    assert!(matches!(
        try_acquire_writer_lock_at_path(&root, &pid_path, "builder", || {
            read_index_identity_at_database(&db_path)
        })
        .unwrap(),
        WriterAcquire::Taken { existing: Some(ref existing), pid_path: ref path }
            if existing.pid == pid && *path == pid_path
    ));
    assert_eq!(std::fs::read(&pid_path).unwrap(), before);

    let independent = tmp.join("independent");
    let copy = ::store::location::database_path_in(&independent, None);
    std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
    std::fs::copy(&db_path, copy).unwrap();
    holder.root = Some(
        std::fs::canonicalize(&independent)
            .unwrap()
            .to_str()
            .unwrap()
            .into(),
    );
    put(&pid_path, &holder);
    let WriterAcquire::Acquired { info, .. } =
        try_acquire_writer_lock_at_path(&root, &pid_path, "builder", || {
            read_index_identity_at_database(&db_path)
        })
        .unwrap()
    else {
        panic!("independent copied holder was not replaced");
    };
    assert_eq!(info.pid, std::process::id());
    assert_eq!(info.dir_id.as_deref(), Some(current.dir_id.as_str()));
    assert_eq!(info.db_id.as_deref(), Some(current.db_id.as_str()));
    assert_eq!(
        serde_json::from_slice::<WriterLockInfo>(&std::fs::read(&pid_path).unwrap()).unwrap(),
        info
    );
}

#[test]
fn selected_db_leaves_an_unreadable_holder_in_place_and_reports_it_taken() {
    let (_tmp, root) = project("selected-acquire-unreadable", "p");
    let pid_path = root.join("data/writer.pid");
    std::fs::create_dir_all(&pid_path).unwrap();
    let got = try_acquire_writer_lock_at_path(&root, &pid_path, "seed", || None).unwrap();
    assert_eq!(
        got,
        WriterAcquire::Taken {
            existing: None,
            pid_path: pid_path.clone()
        }
    );
    assert!(pid_path.is_dir());
}
