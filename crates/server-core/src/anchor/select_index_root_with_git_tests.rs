// codechi:test rit
use ::shared::git::default_vcs;
use ::shared::test_repo::add_worktree;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;
use ::repo_state::classify_nested_repository_vcs;
use ::repo_state::NestedVerdict;
use super::select_index_root_for_call_tests::marker;
use super::select_index_root_with_git::select_index_root_with_git;

mod integration {
    use super::*;

    #[test]
    fn rit_only_the_builder_context_rejects_an_index_above_a_foreign_nested_repository() {
        let tmp = TempDir::new("select-call-foreign-ancestor");
        let outer = init_repo(&tmp.join("outer"));
        marker(&outer);
        let inner = init_repo(&outer.join("inner"));
        let path = inner.join("src/missing");
        assert!(matches!(
            classify_nested_repository_vcs(&default_vcs(), &path, &outer),
            NestedVerdict::Nested(_)
        ));
        assert_eq!(select_index_root_with_git(&default_vcs(), &path, false, &|dir| ::store::location::is_initialized_in(dir, None)), Some(outer));
        assert_eq!(select_index_root_with_git(&default_vcs(), &path, true, &|dir| ::store::location::is_initialized_in(dir, None)), None);
        marker(&inner);
        for has_builder in [false, true] {
            assert_eq!(
                select_index_root_with_git(&default_vcs(), &path, has_builder, &|dir| ::store::location::is_initialized_in(dir, None)),
                Some(inner.clone())
            );
        }
    }

    #[test]
    fn rit_an_unknown_nested_repository_verdict_fails_closed_only_with_a_builder() {
        let tmp = TempDir::new("select-call-unknown-nested");
        let outer = init_repo(&tmp.join("outer"));
        marker(&outer);
        let inner = outer.join("broken-repo");
        std::fs::create_dir_all(inner.join("src")).unwrap();
        // Git must fail at this existing entry, rather than discovering the valid outer repository.
        // This avoids process-wide PATH or git-environment changes in concurrently running tests.
        std::fs::write(inner.join(".git"), b"not a gitfile\n").unwrap();
        let path = inner.join("src");
        assert!(matches!(
            classify_nested_repository_vcs(&default_vcs(), &path, &outer),
            NestedVerdict::Unknown { .. }
        ));
        assert_eq!(select_index_root_with_git(&default_vcs(), &path, false, &|dir| ::store::location::is_initialized_in(dir, None)), Some(outer));
        assert_eq!(select_index_root_with_git(&default_vcs(), &path, true, &|dir| ::store::location::is_initialized_in(dir, None)), None);
    }

    #[test]
    fn rit_both_contexts_allow_a_linked_worktree_to_borrow_a_same_repository_ancestor_index() {
        let tmp = TempDir::new("select-call-linked-borrow");
        let root = init_repo(&tmp.join("main"));
        let linked = root.join("linked");
        add_worktree(&root, &linked);
        marker(&root);
        assert!(linked.join(".git").is_file());
        let path = linked.join("src/not-created/tail");
        assert!(matches!(
            classify_nested_repository_vcs(&default_vcs(), &path, &root),
            NestedVerdict::NotNested
        ));
        for has_builder in [false, true] {
            assert_eq!(
                select_index_root_with_git(&default_vcs(), &path, has_builder, &|dir| ::store::location::is_initialized_in(dir, None)),
                Some(root.clone()),
                "has_builder={has_builder}"
            );
        }
    }

    #[test]
    fn rit_an_outer_index_is_not_a_nested_repositories_own_index() {
        let tmp = TempDir::new("select-own-nested");
        let outer = init_repo(&tmp.join("outer"));
        marker(&outer);
        let inner = init_repo(&outer.join("inner"));
        assert_eq!(select_index_root_with_git(&default_vcs(), &inner.join("src/missing"), true, &|dir| ::store::location::is_initialized_in(dir, None)), None);
        marker(&inner);
        assert_eq!(select_index_root_with_git(&default_vcs(), &inner.join("src"), true, &|dir| ::store::location::is_initialized_in(dir, None)), Some(inner));
    }

    #[test]
    fn rit_a_linked_worktree_can_still_resolve_to_its_own_repositories_borrowed_index() {
        let tmp = TempDir::new("select-own-borrowed");
        let root = init_repo(&tmp.join("main"));
        let linked = root.join("linked");
        add_worktree(&root, &linked);
        marker(&root);
        assert_eq!(select_index_root_with_git(&default_vcs(), &linked.join("src"), true, &|dir| ::store::location::is_initialized_in(dir, None)), Some(root));
    }
}
