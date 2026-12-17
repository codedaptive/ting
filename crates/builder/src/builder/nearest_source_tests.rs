// codechi:test rit
mod integration {
    #[test]
    fn zit_a_path_outside_any_git_worktree_has_no_source() {
        use super::super::nearest_source::nearest_source;
        use ::repo_state::git::temp_dir;

        let dir = temp_dir("nearest-source-no-worktree");
        assert_eq!(nearest_source(&dir, None), None);
    }
}
