// codechi:test zit
mod integration {
    use crate::git::{canonical_path, default_vcs, Vcs};
    use crate::test_repo::{add_worktree, init_repo, TempDir};
    use ccvcslib::OwnRepository;

    // A real repository: the program's Vcs answers from what git finds on disk. Every expected value is the fixture's
    // layout: `main` (a repository with `src/deep/sub`), `wt` (a linked worktree of `main`) and `plain` (no `.git`).
    #[test]
    fn zit_default_vcs_answers_from_the_fixture_repository() {
        let tmp = TempDir::new("default-vcs");
        let main = init_repo(&tmp.join("main"));
        let wt = tmp.join("wt");
        add_worktree(&main, &wt);
        let plain = tmp.join("plain");
        std::fs::create_dir_all(&plain).unwrap();
        let vcs = default_vcs();

        let roots = [
            ("main, from a deep folder", main.join("src/deep/sub"), main.clone()),
            ("linked worktree, from its src", wt.join("src"), wt.clone()),
        ];
        for (row, dir, want) in roots {
            assert_eq!(vcs.working_copy_root(&dir).map(|p| canonical_path(&p)), Ok(want), "root: {row}");
        }

        let stores = [
            ("main", main.join("src"), main.join(".git")),
            ("linked worktree shares main's store", wt.clone(), main.join(".git")),
        ];
        for (row, dir, want) in stores {
            assert_eq!(vcs.shared_store(&dir).map(|p| canonical_path(&p)), Ok(want), "store: {row}");
        }

        let owns = [
            ("main checkout", main.clone(), OwnRepository::Embedded),
            ("linked worktree", wt.clone(), OwnRepository::OtherWorkingCopy),
            ("folder inside main", main.join("src"), OwnRepository::None),
            ("folder outside any repository", plain, OwnRepository::None),
        ];
        for (row, dir, want) in owns {
            assert_eq!(vcs.own_repository(&dir), Ok(want), "own: {row}");
        }
    }
}
