// codechi:test rit
use super::test_project::project;
use ::store::location::DEFAULT_INDEX_DIR;
use super::{is_foreign_lock_record_with_identity, IndexIdentity, WriterLockInfo};
#[cfg(unix)]
use super::{read_index_identity, read_index_identity_at_database};
#[cfg(unix)]
use ::store::location::database_path_in;
#[cfg(unix)]
use std::os::unix::fs::symlink;
#[cfg(unix)]
use std::path::Path;

fn record(root: &str, dir: &str, db: &str) -> WriterLockInfo {
    WriterLockInfo {
        pid: std::process::id(),
        mode: "builder".into(),
        started_at: 1,
        state_dir: None,
        ready: None,
        root: Some(root.into()),
        dir_id: Some(dir.into()),
        db_id: Some(db.into()),
        pid_start: None,
    }
}

fn selected(dir: &str, db: &str, links: u64) -> Option<IndexIdentity> {
    Some(IndexIdentity {
        dir_id: dir.into(),
        db_id: db.into(),
        db_links: links,
    })
}

#[cfg(unix)]
fn stale_record(root: &Path, current: &IndexIdentity) -> WriterLockInfo {
    assert_eq!(current.db_links, 1);
    assert_ne!(current.dir_id, "9:9");
    assert_ne!(current.db_id, "9:8");
    record(
        std::fs::canonicalize(root).unwrap().to_str().unwrap(),
        "9:9",
        "9:8",
    )
}

#[cfg(unix)]
#[test]
fn fork_delta_shared_index_directory_is_not_foreign() {
    let (tmp, root) = project("fork-delta-dir", "p");
    let other = tmp.join("other");
    std::fs::create_dir(&other).unwrap();
    symlink(root.join(DEFAULT_INDEX_DIR), other.join(DEFAULT_INDEX_DIR)).unwrap();
    let current = read_index_identity(&root).unwrap();
    let copied = stale_record(&other, &current);
    assert!(!is_foreign_lock_record_with_identity(&copied, &root, None, || {
        Some(current)
    }));
}

#[cfg(unix)]
#[test]
fn fork_delta_shared_database_in_another_directory_is_not_foreign() {
    let (tmp, root) = project("fork-delta-db", "p");
    let other = tmp.join("other");
    std::fs::create_dir_all(other.join(DEFAULT_INDEX_DIR)).unwrap();
    symlink(database_path_in(&root, None), database_path_in(&other, None)).unwrap();
    let current = read_index_identity_at_database(&database_path_in(&root, None)).unwrap();
    let copied = stale_record(&other, &current);
    assert!(!is_foreign_lock_record_with_identity(&copied, &root, None, || {
        Some(current)
    }));
}

#[cfg(unix)]
#[test]
fn fork_delta_shared_directory_without_readable_database_is_not_foreign() {
    let (tmp, root) = project("fork-delta-dir-no-db", "p");
    let other = tmp.join("other");
    std::fs::create_dir(&other).unwrap();
    symlink(root.join(DEFAULT_INDEX_DIR), other.join(DEFAULT_INDEX_DIR)).unwrap();
    let mut current = read_index_identity(&root).unwrap();
    current.db_id = format!("selected:{}", current.db_id);
    let copied = stale_record(&other, &current);
    std::fs::remove_file(database_path_in(&root, None)).unwrap();
    assert!(read_index_identity(&other).is_none());
    assert!(!is_foreign_lock_record_with_identity(&copied, &root, None, || {
        Some(current)
    }));
}

#[cfg(unix)]
#[test]
fn fork_delta_independent_copy_is_foreign() {
    let (tmp, root) = project("fork-delta-copy", "p");
    let other = tmp.join("other");
    std::fs::create_dir_all(other.join(DEFAULT_INDEX_DIR)).unwrap();
    std::fs::copy(database_path_in(&root, None), database_path_in(&other, None)).unwrap();
    let current = read_index_identity(&root).unwrap();
    let copied = stale_record(&other, &current);
    assert!(is_foreign_lock_record_with_identity(&copied, &root, None, || {
        Some(current)
    }));
}

#[cfg(unix)]
fn selected_index_identity(root: &Path) -> IndexIdentity {
    std::fs::create_dir(root.join("sel")).unwrap();
    std::fs::write(root.join("sel/index.db"), "selected db").unwrap();
    let current = read_index_identity_at_database(&root.join("sel/index.db")).unwrap();
    let root_based = read_index_identity(root).unwrap();
    assert_ne!(current.dir_id, root_based.dir_id);
    assert_ne!(current.db_id, root_based.db_id);
    current
}

#[cfg(unix)]
#[test]
fn fork_delta_selected_directory_alias_is_not_foreign() {
    let (tmp, root) = project("fork-delta-selected-dir", "p");
    let current = selected_index_identity(&root);
    let other = tmp.join("other");
    std::fs::create_dir(&other).unwrap();
    symlink(root.join("sel"), other.join(DEFAULT_INDEX_DIR)).unwrap();
    assert!(read_index_identity(&other).is_none());
    let copied = stale_record(&other, &current);
    assert!(!is_foreign_lock_record_with_identity(&copied, &root, None, || {
        Some(current)
    }));
}

#[cfg(unix)]
#[test]
fn fork_delta_root_based_directory_alias_is_foreign_to_selected_index() {
    let (tmp, root) = project("fork-delta-root-based-dir", "p");
    let current = selected_index_identity(&root);
    let other = tmp.join("other");
    std::fs::create_dir(&other).unwrap();
    symlink(root.join(DEFAULT_INDEX_DIR), other.join(DEFAULT_INDEX_DIR)).unwrap();
    let copied = stale_record(&other, &current);
    assert!(is_foreign_lock_record_with_identity(&copied, &root, None, || {
        Some(current)
    }));
}

#[cfg(unix)]
#[test]
fn fork_delta_selected_database_alias_is_not_foreign() {
    let (tmp, root) = project("fork-delta-selected-db", "p");
    let current = selected_index_identity(&root);
    let other = tmp.join("other");
    std::fs::create_dir_all(other.join(DEFAULT_INDEX_DIR)).unwrap();
    symlink(root.join("sel/index.db"), database_path_in(&other, None)).unwrap();
    assert_ne!(read_index_identity(&other).unwrap().dir_id, current.dir_id);
    let copied = stale_record(&other, &current);
    assert!(!is_foreign_lock_record_with_identity(&copied, &root, None, || {
        Some(current)
    }));
}

#[cfg(unix)]
#[test]
fn fork_delta_root_based_database_alias_is_foreign_to_selected_index() {
    let (tmp, root) = project("fork-delta-root-based-db", "p");
    let current = selected_index_identity(&root);
    let other = tmp.join("other");
    std::fs::create_dir_all(other.join(DEFAULT_INDEX_DIR)).unwrap();
    symlink(database_path_in(&root, None), database_path_in(&other, None)).unwrap();
    let copied = stale_record(&other, &current);
    assert!(is_foreign_lock_record_with_identity(&copied, &root, None, || {
        Some(current)
    }));
}

#[test]
fn selected_db_copied_record_is_foreign_only_against_a_readable_different_identity() {
    let (_tmp, root) = project("selected-foreign-copy", "p");
    let copied = record("/elsewhere", "9:9", "9:8");
    assert!(is_foreign_lock_record_with_identity(&copied, &root, None, || {
        selected("11:12", "11:13", 1)
    }));
    assert!(!is_foreign_lock_record_with_identity(&copied, &root, None, || None));
}

#[test]
fn selected_db_a_record_of_this_root_or_of_the_selected_index_is_not_foreign() {
    let (_tmp, root) = project("selected-foreign-ours", "p");
    let real = std::fs::canonicalize(&root).unwrap();
    let here = record(real.to_str().unwrap(), "9:9", "9:8");
    assert!(!is_foreign_lock_record_with_identity(&here, &root, None, || {
        selected("11:12", "11:13", 1)
    }));
    let named = record("/elsewhere", "9:9", "9:8");
    assert!(!is_foreign_lock_record_with_identity(&named, &root, None, || {
        selected("9:9", "9:8", 1)
    }));
}

#[test]
fn selected_db_a_hard_linked_selected_database_shares_its_records() {
    let (_tmp, root) = project("selected-foreign-links", "p");
    let copied = record("/elsewhere", "9:9", "9:8");
    assert!(!is_foreign_lock_record_with_identity(&copied, &root, None, || {
        selected("11:12", "11:13", 2)
    }));
}

#[test]
fn selected_db_a_live_pid_that_started_at_another_time_is_foreign_without_an_identity() {
    let (_tmp, root) = project("selected-foreign-reused", "p");
    let mut reused = WriterLockInfo {
        pid: std::process::id(),
        mode: "builder".into(),
        started_at: 1,
        state_dir: None,
        ready: None,
        root: None,
        dir_id: None,
        db_id: None,
        pid_start: Some("another start".into()),
    };
    assert!(is_foreign_lock_record_with_identity(&reused, &root, None, || None));
    reused.pid_start = None;
    assert!(!is_foreign_lock_record_with_identity(&reused, &root, None, || None));
}

#[cfg(unix)]
#[test]
fn named_folder_copied_index_probes_the_recorded_root_s_named_folder() {
    let (tmp, root) = project("named-folder-probe", "p");
    let db = ::store::location::database_path_in(&root, Some("sel"));
    std::fs::create_dir_all(root.join("sel")).unwrap();
    std::fs::write(&db, "selected db").unwrap();
    let current = read_index_identity_at_database(&db).unwrap();
    let alias = tmp.join("alias");
    std::fs::create_dir(&alias).unwrap();
    symlink(root.join("sel"), alias.join("sel")).unwrap();
    let copy = tmp.join("copy");
    std::fs::create_dir_all(copy.join("sel")).unwrap();
    std::fs::copy(&db, copy.join("sel").join(::store::location::DATABASE_FILENAME)).unwrap();
    let cases = [
        ("alias", &alias, Some("sel"), false),
        ("independent copy", &copy, Some("sel"), true),
        ("alias judged by the default folder", &alias, None, true),
    ];
    for (case, other, folder, expected) in cases {
        let copied = stale_record(other, &current);
        let got = is_foreign_lock_record_with_identity(&copied, &root, folder, || {
            read_index_identity_at_database(&db)
        });
        assert_eq!(got, expected, "{case}");
    }
}
