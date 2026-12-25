// codechi:test zit
mod integration {
    use std::collections::BTreeSet;
    use std::fs;
    use ::repo_state::git::temp_dir;
    use super::super::clear_data_folder::clear_data_folder;

    #[test]
    fn clear_data_folder_keeps_foreign_and_lock_entries() {
        for (name, foreign_store, scratch_foreign, scratch_store, expected) in [
            ("ting-rebuild-store", false, false, "ting", vec![".gitignore", "notes.txt", "rebuild.pid", "sidecar", "writer.pid"]),
            ("foreign-rebuild", false, true, "", vec![".gitignore", "notes.txt", "rebuild", "rebuild.pid", "sidecar", "writer.pid"]),
            ("foreign-rebuild-store", false, false, "not sqlite", vec![".gitignore", "notes.txt", "rebuild", "rebuild.pid", "sidecar", "writer.pid"]),
            ("ting-rebuild-store-with-wal", false, false, "ting-wal", vec![".gitignore", "notes.txt", "rebuild", "rebuild.pid", "sidecar", "writer.pid"]),
            ("ting-rebuild-store-with-journal", false, false, "ting-journal", vec![".gitignore", "notes.txt", "rebuild", "rebuild.pid", "sidecar", "writer.pid"]),
            ("ting-rebuild-store-with-folder-side", false, false, "ting-folder-side", vec![".gitignore", "notes.txt", "rebuild", "rebuild.pid", "sidecar", "writer.pid"]),
            ("foreign-store", true, false, "", vec![".gitignore", "ccting.db", "ccting.db-journal", "ccting.db-shm", "ccting.db-wal", "db.key", "notes.txt", "rebuild.pid", "sidecar", "writer.pid"]),
        ] {
            let root = temp_dir(name);
            for file in ["ccting.db-wal", "ccting.db-shm", "ccting.db-journal", "ccting-search.db", "db.key", ".gitignore", "writer.pid", "rebuild.pid", "notes.txt"] {
                fs::write(root.join(file), "content").unwrap();
            }
            fs::write(root.join("ccting.db"), if foreign_store { "not sqlite" } else { "" }).unwrap();
            fs::create_dir(root.join("sidecar")).unwrap();
            fs::write(root.join("sidecar/ccting.db"), "nested").unwrap();
            fs::create_dir(root.join("rebuild")).unwrap();
            if scratch_store.starts_with("ting") {
                ::store::Store::open_writer(&root.join("rebuild/ccting.db")).unwrap().close().unwrap();
                match scratch_store {
                    "ting-wal" => fs::write(root.join("rebuild/ccting.db-wal"), "pending").unwrap(),
                    "ting-journal" => fs::write(root.join("rebuild/ccting.db-journal"), "pending").unwrap(),
                    "ting-folder-side" => fs::create_dir(root.join("rebuild/ccting.db-shm")).unwrap(),
                    _ => {}
                }
            } else {
                fs::write(root.join("rebuild/ccting.db"), scratch_store).unwrap();
            }
            if scratch_foreign { fs::write(root.join("rebuild/notes.txt"), "scratch notes").unwrap(); }
            let cleared = clear_data_folder(&root);
            if !foreign_store { assert!(cleared, "{name}"); }
            let actual: BTreeSet<_> = fs::read_dir(&root).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
            let expected: BTreeSet<_> = expected.into_iter().map(str::to_owned).collect();
            assert_eq!(actual, expected, "{name}");
            if foreign_store {
                assert_eq!(fs::read_to_string(root.join("ccting.db")).unwrap(), "not sqlite");
                for file in ["ccting.db-wal", "ccting.db-shm", "ccting.db-journal", "db.key"] {
                    assert_eq!(fs::read_to_string(root.join(file)).unwrap(), "content", "{name} {file}");
                }
            }
            assert_eq!(fs::read_to_string(root.join("sidecar/ccting.db")).unwrap(), "nested");
            if scratch_foreign { assert_eq!(fs::read_to_string(root.join("rebuild/notes.txt")).unwrap(), "scratch notes"); }
            if scratch_store.starts_with("ting-") {
                assert!(root.join("rebuild/ccting.db").is_file(), "{name}");
            }
            match scratch_store {
                "ting-wal" => assert_eq!(fs::read_to_string(root.join("rebuild/ccting.db-wal")).unwrap(), "pending", "{name}"),
                "ting-journal" => assert_eq!(fs::read_to_string(root.join("rebuild/ccting.db-journal")).unwrap(), "pending", "{name}"),
                "ting-folder-side" => assert!(root.join("rebuild/ccting.db-shm").is_dir(), "{name}"),
                _ => {}
            }
            if !scratch_store.is_empty() && !scratch_store.starts_with("ting") {
                assert_eq!(fs::read_to_string(root.join("rebuild/ccting.db")).unwrap(), scratch_store, "{name}");
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn clear_data_folder_keeps_an_unclassifiable_store_and_its_files() {
        use std::os::unix::fs::PermissionsExt;
        use std::path::PathBuf;

        struct RestorePermissions(PathBuf, fs::Permissions);
        impl Drop for RestorePermissions {
            fn drop(&mut self) {
                let _ = fs::set_permissions(&self.0, self.1.clone());
            }
        }

        let root = temp_dir("clear-data-unclassifiable");
        let db = root.join("ccting.db");
        for (name, content) in [("ccting.db", "store"), ("ccting.db-wal", "wal"), ("db.key", "key")] {
            fs::write(root.join(name), content).unwrap();
        }
        let restore = RestorePermissions(db.clone(), fs::metadata(&db).unwrap().permissions());
        fs::set_permissions(&db, fs::Permissions::from_mode(0o000)).unwrap();
        let _ = clear_data_folder(&root);
        drop(restore);
        for (name, content) in [("ccting.db", "store"), ("ccting.db-wal", "wal"), ("db.key", "key")] {
            assert_eq!(fs::read_to_string(root.join(name)).unwrap(), content, "{name}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn clear_data_folder_preserves_named_directories_and_unlinks_links() {
        use std::os::unix::fs::symlink;
        let root = temp_dir("clear-data-link");
        let outside = root.join("notes.txt");
        fs::write(&outside, "outside").unwrap();
        symlink(&outside, root.join("ccting.db")).unwrap();
        fs::create_dir(root.join("ccting-search.db")).unwrap();
        fs::write(root.join("ccting-search.db/part"), "inside").unwrap();
        assert!(clear_data_folder(&root));
        assert!(fs::symlink_metadata(root.join("ccting.db")).is_err());
        assert_eq!(fs::read_to_string(&outside).unwrap(), "outside");
        assert_eq!(fs::read_to_string(root.join("ccting-search.db/part")).unwrap(), "inside");
    }
}
