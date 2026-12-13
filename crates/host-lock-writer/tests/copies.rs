use host_lock_index::IndexIdentity;
use host_lock_writer::*;
use shared::test_support::TempDir;
use std::fs;

#[test]
fn a_copy_requires_a_different_root_two_changed_stamps_and_a_single_link() {
    let tmp = TempDir::new("copy");
    let pid = tmp.join("writer.pid");
    let mut record = WriterLockInfo::stamped(&tmp.join("original"), "builder", 1);
    record.dir_id = Some("d".into());
    record.db_id = Some("b".into());
    fs::write(&pid, serde_json::to_vec(&record).unwrap()).unwrap();
    let read = |identity| read_writer_lock_at_path(&tmp.path, &pid, None, || identity);
    assert_eq!(read(None), Some(record.clone()));
    for (dir, db, links, foreign) in [
        ("d", "new", 1, false),
        ("new", "b", 1, false),
        ("x", "y", 2, false),
        ("x", "y", 1, true),
    ] {
        let id = IndexIdentity {
            dir_id: dir.into(),
            db_id: db.into(),
            db_links: links,
        };
        assert_eq!(read(Some(id)).is_none(), foreign);
    }
    record.root = Some(tmp.path.to_string_lossy().into_owned());
    fs::write(&pid, serde_json::to_vec(&record).unwrap()).unwrap();
    assert_eq!(
        read(Some(IndexIdentity {
            dir_id: "x".into(),
            db_id: "y".into(),
            db_links: 1
        })),
        Some(record)
    );
}

#[cfg(unix)]
#[test]
fn a_named_folder_or_database_alias_keeps_a_live_holder_with_old_stamps() {
    use host_lock_index::read_index_identity_at_database;
    use std::os::unix::{fs::symlink, process::parent_id};
    use store::location::database_path_in;
    let tmp = TempDir::new("selected");
    let folder = Some("sel");
    let db = database_path_in(&tmp.path, folder);
    fs::create_dir(tmp.join("sel")).unwrap();
    fs::write(&db, "selected database").unwrap();
    let path = tmp.join("sel/writer.pid");
    let identity = || read_index_identity_at_database(&db);
    let alias = tmp.join("alias");
    fs::create_dir(&alias).unwrap();
    symlink(tmp.join("sel"), alias.join("sel")).unwrap();
    let mut record = WriterLockInfo::stamped(&alias, "builder", 1);
    record.pid = parent_id();
    record.pid_start = None;
    record.dir_id = Some("old dir".into());
    record.db_id = Some("old db".into());
    let raw = serde_json::to_vec(&record).unwrap();
    fs::write(&path, &raw).unwrap();
    let acquire = || try_acquire_writer_lock_at_path_in(&tmp.path, &path, "seed", folder, identity).unwrap();
    assert!(matches!(acquire(), WriterAcquire::Taken { existing: Some(_), .. }));
    fs::remove_file(alias.join("sel")).unwrap();
    fs::create_dir(alias.join("sel")).unwrap();
    let other = database_path_in(&alias, folder);
    symlink(&db, &other).unwrap();
    assert!(matches!(acquire(), WriterAcquire::Taken { existing: Some(_), .. }));
    assert_eq!(fs::read(&path).unwrap(), raw);
    fs::remove_file(&other).unwrap();
    fs::copy(&db, &other).unwrap();
    let WriterAcquire::Acquired { info, .. } = acquire() else {
        panic!("copy should be replaceable")
    };
    let id = identity().unwrap();
    assert_eq!(info.dir_id, Some(id.dir_id));
    assert_eq!(info.db_id, Some(id.db_id));
}
