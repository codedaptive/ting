// codechi:test zit
mod integration {
    use crate::git::{default_vcs, working_copy_root};
    use crate::test_repo::{add_worktree, init_repo, TempDir};

    #[test]
    fn zit_working_copy_root_resolves_fixture_paths() {
        let tmp = TempDir::new("working-copy-root");
        let repo = init_repo(&tmp.join("repo"));
        let wt = tmp.join("wt");
        add_worktree(&repo, &wt);
        let plain = tmp.join("plain");
        std::fs::create_dir(&plain).unwrap();
        #[cfg(unix)]
        std::os::unix::fs::symlink(&repo, tmp.join("link")).unwrap();

        let rows = [
            ("nested directory", repo.join("src/deep/sub"), Some(repo.clone())),
            ("linked worktree", wt.join("src/deep"), Some(wt)),
            #[cfg(unix)]
            ("symlinked path", tmp.join("link/src"), Some(repo.clone())),
            ("missing directory", repo.join("not/created"), Some(repo)),
            ("outside a repository", plain, None),
        ];
        for (row, dir, want) in rows {
            assert_eq!(working_copy_root(&default_vcs(), &dir), want, "{row}");
        }
    }
}
