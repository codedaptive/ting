use host_lock_index::*;
use shared::test_support::TempDir;
#[cfg(unix)]
use std::fs;

#[test]
fn named_folders_are_trimmed_and_blank_names_use_the_process_folder() {
    let tmp = TempDir::new("pid-path");
    let root = &tmp.path;
    for name in [None, Some("  ")] {
        assert_eq!(
            writer_pid_path_in(root, name, "writer.pid"),
            store::location::index_dir(root).join("writer.pid")
        );
    }
    let missing = tmp.join("absent");
    assert_eq!(
        writer_pid_path_in(&missing, Some(" custom "), "writer.pid"),
        missing.join("custom/writer.pid")
    );
    #[cfg(unix)]
    {
        let real = tmp.join("real");
        fs::create_dir(&real).unwrap();
        std::os::unix::fs::symlink(&real, tmp.join("alias")).unwrap();
        assert_eq!(
            writer_pid_path_in(&tmp.join("alias"), Some("sel"), "writer.pid"),
            real.join("sel/writer.pid")
        );
    }
}

#[cfg(unix)]
#[test]
fn the_selected_database_and_folder_have_independent_identities_and_links() {
    use std::os::unix::fs::MetadataExt;
    let tmp = TempDir::new("db-id");
    let db = tmp.join("selected/db");
    fs::create_dir(tmp.join("selected")).unwrap();
    fs::write(&db, "uninitialized").unwrap();
    let id = read_index_identity_at_database(&db).unwrap();
    let key = |p| {
        let m = fs::metadata(p).unwrap();
        format!("{}:{}", m.dev(), m.ino())
    };
    assert_eq!(id.dir_id, key(db.parent().unwrap()));
    assert_eq!(id.db_id, key(db.as_path()));
    assert_eq!(id.db_links, 1);
    fs::hard_link(&db, tmp.join("another")).unwrap();
    assert_eq!(
        read_index_identity_at_database(&db),
        Some(IndexIdentity { db_links: 2, ..id })
    );
    fs::remove_file(&db).unwrap();
    assert!(read_index_identity_at_database(&db).is_none());
}
