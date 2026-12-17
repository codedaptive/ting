// codechi:test rit
mod integration {
    use super::super::builder_test_support::service;
    use super::super::SeedOutcome;
    use ::repo_state::git::temp_dir;
    use ::store::location::database_path_in;
    use ::store::Store;

    /// A folder outside git indexed only under `cg-alt`: that folder's seed finds its index, the default folder's has
    /// none and, outside git, no sibling to copy (SPEC rule 39: one folder's index is never another's).
    #[test]
    fn zit_seed_worktree_in_reads_only_its_folders_index() {
        let dir = temp_dir("service-seed-worktree-in");
        let store = Store::open_writer(&database_path_in(&dir, Some("cg-alt"))).unwrap();
        store.set_metadata("fixture", "value", 1).unwrap();
        store.close().unwrap();
        let (service, _) = service("service-seed-worktree-in");
        let root = std::fs::canonicalize(&*dir).unwrap().to_string_lossy().into_owned();
        assert_eq!(service.seed_worktree_in(&dir, Some("cg-alt")), SeedOutcome::AlreadyIndexed { root });
        assert_eq!(service.seed_worktree_in(&dir, None), SeedOutcome::NoSibling);
    }
}
