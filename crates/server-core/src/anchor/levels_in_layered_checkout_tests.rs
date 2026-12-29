// codechi:test zit
mod integration {
    use super::super::levels_in_layered_checkout::levels_in_layered_checkout;
    use ::shared::test_repo::{git, TempDir};
    use std::path::Path;

    #[test]
    fn levels_in_layered_checkout_bounds_only_a_checkout_with_layers() {
        let tmp = TempDir::new("levels-in-layered-checkout");
        let (layered, one_level) = (tmp.join("layered"), tmp.join("one-level"));
        for repo in [&layered, &one_level] {
            std::fs::create_dir(repo).unwrap();
            git(repo, &["init", "-q", "-b", "main"]);
            git(repo, &["config", "ccvcslib.trunk", "main"]);
            git(repo, &["commit", "-q", "--allow-empty", "-m", "base"]);
        }
        git(&layered, &["checkout", "-q", "-b", "child"]);
        git(&layered, &["config", "branch.child.ccvcslibparent", "main"]);
        let mut rows = vec![
            ("layered root", layered.clone(), 1),
            ("two folders below a layered root", layered.join("src/app"), 3),
            ("one-level repository", one_level, usize::MAX),
            ("no repository", Path::new("/").to_path_buf(), usize::MAX),
        ];
        #[cfg(unix)]
        {
            std::fs::create_dir_all(layered.join("a")).unwrap();
            std::fs::create_dir_all(layered.join("b/c/d")).unwrap();
            std::fs::create_dir_all(layered.join("src/x")).unwrap();
            std::os::unix::fs::symlink(layered.join("b/c/d"), layered.join("a/link")).unwrap();
            std::os::unix::fs::symlink(layered.join("src"), tmp.join("outside")).unwrap();
            rows.push(("symlink inside checkout", layered.join("a/link"), 3));
            rows.push(("symlink outside checkout", tmp.join("outside/x"), 2));
        }
        let mut failures = Vec::new();
        for (case, start, expected) in rows {
            if std::panic::catch_unwind(|| assert_eq!(levels_in_layered_checkout(&start), expected, "{case}")).is_err() {
                failures.push(case);
            }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }
}
