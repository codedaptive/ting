// codechi:test zit
mod integration {
    use std::collections::BTreeSet;
    use std::fs;
    use ::repo_state::git::temp_dir;
    use super::super::clear_data_folder::clear_data_folder;

    #[test]
    fn clear_data_folder_keeps_foreign_and_lock_entries() {
        for (name, scratch_foreign, expected) in [
            ("empty-rebuild", false, vec![".gitignore", "notes.txt", "rebuild.pid", "sidecar", "writer.pid"]),
            ("foreign-rebuild", true, vec![".gitignore", "notes.txt", "rebuild", "rebuild.pid", "sidecar", "writer.pid"]),
        ] {
            let root = temp_dir(name);
            for file in ["ccting.db", "ccting.db-wal", "ccting-search.db", "db.key", ".gitignore", "writer.pid", "rebuild.pid", "notes.txt"] {
                fs::write(root.join(file), "content").unwrap();
            }
            fs::create_dir(root.join("sidecar")).unwrap();
            fs::write(root.join("sidecar/ccting.db"), "nested").unwrap();
            fs::create_dir(root.join("rebuild")).unwrap();
            fs::write(root.join("rebuild/ccting.db"), "scratch").unwrap();
            if scratch_foreign { fs::write(root.join("rebuild/notes.txt"), "scratch notes").unwrap(); }
            assert!(clear_data_folder(&root), "{name}");
            let actual: BTreeSet<_> = fs::read_dir(&root).unwrap().map(|e| e.unwrap().file_name().into_string().unwrap()).collect();
            let expected: BTreeSet<_> = expected.into_iter().map(str::to_owned).collect();
            assert_eq!(actual, expected, "{name}");
            assert_eq!(fs::read_to_string(root.join("sidecar/ccting.db")).unwrap(), "nested");
            if scratch_foreign { assert_eq!(fs::read_to_string(root.join("rebuild/notes.txt")).unwrap(), "scratch notes"); }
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
