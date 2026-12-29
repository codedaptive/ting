// codechi:test zit
mod integration {
    use super::super::levels_below_root::levels_below_root;
    use ::shared::test_repo::TempDir;

    #[test]
    fn levels_below_root_counts_canonical_ancestors_inside_root() {
        let tmp = TempDir::new("levels-below-root");
        let root = tmp.join("repo");
        std::fs::create_dir_all(root.join("src/app")).unwrap();
        let root = std::fs::canonicalize(root).unwrap();
        let mut rows = vec![
            ("root", root.clone(), 1),
            ("two folders below root", root.join("src/app"), 3),
            ("outside root", tmp.path.clone(), 0),
            ("missing tail", root.join("new/dir"), 3),
        ];
        #[cfg(unix)]
        {
            std::fs::create_dir_all(root.join("a")).unwrap();
            std::fs::create_dir_all(root.join("b/c/d")).unwrap();
            std::fs::create_dir_all(tmp.join("elsewhere")).unwrap();
            std::os::unix::fs::symlink(root.join("b/c/d"), root.join("a/link")).unwrap();
            std::os::unix::fs::symlink(tmp.join("elsewhere"), root.join("a/out")).unwrap();
            rows.push(("symlink inside root", root.join("a/link"), 3));
            rows.push(("symlink outside root", root.join("a/out"), 0));
        }
        let mut failures = Vec::new();
        for (case, start, expected) in rows {
            if std::panic::catch_unwind(|| assert_eq!(levels_below_root(&start, &root), expected, "{case}")).is_err() {
                failures.push(case);
            }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }
}
