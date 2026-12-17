// codechi:test rit
mod integration {
    use super::super::find_on_path::find_on_path;
    use shared::test_support::TempDir;
    use std::path::PathBuf;

    #[test]
    fn zit_first_file_on_the_supplied_path() {
        let t = TempDir::new("find-on-path");
        std::fs::create_dir_all(t.join("dir/grok")).unwrap();
        for name in ["first", "last"] {
            std::fs::create_dir(t.join(name)).unwrap();
            std::fs::write(t.join(name).join("grok"), "").unwrap();
        }
        let paths = std::env::join_paths([PathBuf::new(), t.join("dir"), t.join("first"), t.join("last")]).unwrap();
        assert_eq!(find_on_path(paths.to_str(), "grok"), Some(t.join("first/grok")));
        assert_eq!(find_on_path(None, "grok"), None);
        assert_eq!(find_on_path(t.join("dir").to_str(), "grok"), None);
    }
}
