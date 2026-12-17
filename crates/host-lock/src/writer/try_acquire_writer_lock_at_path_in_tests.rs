#![cfg(unix)]
// codechi:test rit

use super::test_lock_records::{alias_holder, named_folder_alias, put};
use super::test_project::project;
use super::{read_index_identity_at_database, try_acquire_writer_lock_at_path_in, WriterAcquire};
use ::store::location::DATABASE_FILENAME;
use std::os::unix::process::parent_id;

#[test]
fn named_folder_keeps_a_live_alias_holder_but_replaces_an_independent_copy() {
    let (tmp, root) = project("named-folder-acquire", "p");
    let alias = tmp.join("alias");
    let db = named_folder_alias(&root, &alias);
    let pid_path = root.join("sel/writer.pid");
    let copy = tmp.join("copy");
    std::fs::create_dir_all(copy.join("sel")).unwrap();
    std::fs::copy(&db, copy.join("sel").join(DATABASE_FILENAME)).unwrap();
    let pid = parent_id();
    assert_ne!(pid, std::process::id());
    for (case, other, kept) in [("alias", &alias, true), ("independent copy", &copy, false)] {
        put(&pid_path, &alias_holder(other, pid));
        let before = std::fs::read(&pid_path).unwrap();
        let got = try_acquire_writer_lock_at_path_in(&root, &pid_path, "builder", Some("sel"), || {
            read_index_identity_at_database(&db)
        })
        .unwrap();
        if kept {
            assert!(
                matches!(got, WriterAcquire::Taken { existing: Some(ref e), .. } if e.pid == pid),
                "{case}"
            );
            assert_eq!(std::fs::read(&pid_path).unwrap(), before, "{case}");
        } else {
            assert!(
                matches!(got, WriterAcquire::Acquired { ref info, .. } if info.pid == std::process::id()),
                "{case}"
            );
        }
        std::fs::remove_file(&pid_path).unwrap();
    }
}
