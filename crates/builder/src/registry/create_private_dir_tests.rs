// codechi:test rit
mod integration {
    use repo_state::git::temp_dir;

    use super::super::create_private_dir::create_private_dir;

    #[test]
    fn zit_create_private_dir_makes_a_usable_folder() {
        let root = temp_dir("create-private-dir");
        let dir = root.join("parent").join("child");
        let file = dir.join("contents");
        let contents = b"private directory contents";

        create_private_dir(&dir).unwrap();
        assert!(dir.exists());
        assert!(dir.is_dir());
        std::fs::write(&file, contents).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), contents);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;

            assert_eq!(std::fs::metadata(&dir).unwrap().permissions().mode() & 0o777, 0o700);
        }

        create_private_dir(&dir).unwrap();
        assert_eq!(std::fs::read(&file).unwrap(), contents);
    }
}
