// codechi:test zit
mod integration {
    use std::fs;
    use ::repo_state::git::temp_dir;
    use super::super::clear_rebuild_folder::clear_rebuild_folder;

    #[test]
    fn clear_rebuild_folder_judges_stores_and_clears_other_ting_names() {
        for (name, foreign, sub, foreign_store, expected) in [
            ("ting-only", false, false, false, true),
            ("foreign", true, false, false, false),
            ("subfolder", false, true, false, false),
            ("foreign-store", false, false, true, false),
        ] {
            let root = temp_dir(name);
            let folder = root.join("rebuild");
            fs::create_dir(&folder).unwrap();
            for file in ["ccting.db-wal", "ccting.db-shm", "ccting.db-journal", "ccting-search.db"] {
                fs::write(folder.join(file), if foreign_store { "ting" } else { "" }).unwrap();
            }
            fs::write(folder.join("ccting.db"), if foreign_store { "not sqlite" } else { "" }).unwrap();
            if foreign { fs::write(folder.join("notes.txt"), "notes").unwrap(); }
            if sub {
                fs::create_dir(folder.join("sub")).unwrap();
                fs::write(folder.join("sub/ccting.db"), "nested").unwrap();
            }
            assert_eq!(clear_rebuild_folder(&folder).unwrap(), expected, "{name}");
            if foreign_store {
                assert_eq!(fs::read_to_string(folder.join("ccting.db")).unwrap(), "not sqlite", "{name}");
                for file in ["ccting.db-wal", "ccting.db-shm", "ccting.db-journal"] {
                    assert_eq!(fs::read_to_string(folder.join(file)).unwrap(), "ting", "{name} {file}");
                }
            } else {
                for file in ["ccting.db", "ccting.db-wal", "ccting.db-shm", "ccting.db-journal"] {
                    assert!(!folder.join(file).exists(), "{name} {file}");
                }
            }
            assert!(!folder.join("ccting-search.db").exists(), "{name}");
            assert_eq!(folder.exists(), !expected, "{name}");
            if foreign { assert_eq!(fs::read_to_string(folder.join("notes.txt")).unwrap(), "notes"); }
            if sub { assert_eq!(fs::read_to_string(folder.join("sub/ccting.db")).unwrap(), "nested"); }
        }
        let root = temp_dir("rebuild-absent");
        assert!(clear_rebuild_folder(&root.join("rebuild")).unwrap());
        fs::write(root.join("rebuild"), "not a folder").unwrap();
        assert!(!clear_rebuild_folder(&root.join("rebuild")).unwrap());
        assert_eq!(fs::read_to_string(root.join("rebuild")).unwrap(), "not a folder");
    }

    #[cfg(unix)]
    #[test]
    fn clear_rebuild_folder_unlinks_names_but_not_targets() {
        use std::os::unix::fs::symlink;
        let root = temp_dir("rebuild-link");
        let target = root.join("outside");
        let folder = root.join("rebuild");
        fs::write(&target, "outside").unwrap();
        fs::create_dir(&folder).unwrap();
        symlink(&target, folder.join("ccting.db")).unwrap();
        assert!(clear_rebuild_folder(&folder).unwrap());
        assert!(!folder.exists());
        assert_eq!(fs::read_to_string(&target).unwrap(), "outside");
        symlink(&*root, &folder).unwrap();
        assert!(!clear_rebuild_folder(&folder).unwrap());
        assert!(fs::symlink_metadata(&folder).unwrap().file_type().is_symlink());
    }
}
