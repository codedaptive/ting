// codechi:test zit
mod integration {
    use super::super::levels_below_git_root;
    use ::shared::test_repo::{git, TempDir};

    #[test]
    fn levels_below_git_root_counts_through_the_git_root() {
        let tmp = TempDir::new("levels-below-git-root");
        let repo = tmp.join("repo");
        let nested = repo.join("src/app");
        std::fs::create_dir_all(&nested).unwrap();
        git(&repo, &["init", "-q"]);
        let mut failures = Vec::new();
        for (case, start, expected) in [
            ("two folders below root", nested, 3),
            ("root", repo, 1),
            ("no repository", tmp.path.clone(), usize::MAX),
        ] {
            if std::panic::catch_unwind(|| assert_eq!(levels_below_git_root(&start), expected, "{case}")).is_err() {
                failures.push(case);
            }
        }
        assert!(failures.is_empty(), "failed rows: {failures:?}");
    }
}
