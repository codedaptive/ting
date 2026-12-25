// codechi:test zit
mod integration {
    use std::collections::{BTreeMap, HashSet};
    use std::ffi::OsString;
    use std::fs;
    use std::path::Path;

    use ::repo_state::git::temp_dir;
    use ::store::Store;
    use super::super::foreign_store_names::foreign_store_names;

    fn snapshot(folder: &Path) -> BTreeMap<OsString, Option<Vec<u8>>> {
        fs::read_dir(folder).unwrap().map(|entry| {
            let entry = entry.unwrap();
            let bytes = entry.file_type().unwrap().is_file().then(|| fs::read(entry.path()).unwrap());
            (entry.file_name(), bytes)
        }).collect()
    }

    #[test]
    fn foreign_store_names_identifies_files_without_changing_the_folder() {
        for (name, foreign) in [
            ("empty", false),
            ("ting-store", false),
            ("sqlite-0", true),
            ("sqlite-7", true),
            ("foreign", true),
            ("invalid-header", true),
            ("directory", false),
        ] {
            let folder = temp_dir(&format!("foreign-store-names-{name}"));
            let db = folder.join("ccting.db");
            match name {
                "empty" => fs::write(&db, []).unwrap(),
                "ting-store" => Store::open_writer(&db).unwrap().close().unwrap(),
                "sqlite-0" | "sqlite-7" => {
                    let connection = rusqlite::Connection::open(&db).unwrap();
                    let version = if name == "sqlite-0" { 0 } else { 7 };
                    connection.execute_batch(&format!("CREATE TABLE foreign_data (value TEXT); PRAGMA user_version = {version};")).unwrap();
                }
                "foreign" => fs::write(&db, vec![b'x'; 100]).unwrap(),
                "invalid-header" => {
                    let mut header = vec![0; 100];
                    header[..16].copy_from_slice(b"SQLite format 3\0");
                    fs::write(&db, header).unwrap();
                }
                "directory" => fs::create_dir(&db).unwrap(),
                _ => unreachable!(),
            }
            let before = snapshot(&folder);
            let expected: HashSet<OsString> = if foreign {
                ["ccting.db", "ccting.db-wal", "ccting.db-shm", "ccting.db-journal"].into_iter().map(OsString::from).collect()
            } else {
                HashSet::new()
            };
            assert_eq!(foreign_store_names(&folder).unwrap(), expected, "{name}");
            assert_eq!(snapshot(&folder), before, "{name}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn foreign_store_names_keeps_an_unreadable_store() {
        use std::os::unix::fs::PermissionsExt;
        use std::path::PathBuf;

        struct RestorePermissions(PathBuf, fs::Permissions);
        impl Drop for RestorePermissions {
            fn drop(&mut self) {
                let _ = fs::set_permissions(&self.0, self.1.clone());
            }
        }

        let folder = temp_dir("foreign-store-names-unreadable");
        let db = folder.join("ccting.db");
        fs::write(&db, vec![b'x'; 100]).unwrap();
        let before = snapshot(&folder);
        let restore = RestorePermissions(db.clone(), fs::metadata(&db).unwrap().permissions());
        fs::set_permissions(&db, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::File::open(&db).is_ok() {
            eprintln!("skipped: ccting.db stays readable");
            drop(restore);
            return;
        }
        let found = foreign_store_names(&folder).unwrap();
        drop(restore);
        let expected: HashSet<OsString> = ["ccting.db", "ccting.db-wal", "ccting.db-shm", "ccting.db-journal"].into_iter().map(OsString::from).collect();
        assert_eq!(found, expected);
        assert_eq!(snapshot(&folder), before);
    }
}
