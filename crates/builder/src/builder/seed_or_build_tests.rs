// codechi:test rit
mod integration {
    #[test]
    fn zit_a_path_outside_any_git_worktree_answers_none_and_queues_nothing() {
        use std::time::Duration;
        use super::super::builder_test_support::idle_shared_with;
        use super::super::seed_or_build::seed_or_build;
        use ::repo_state::git::temp_dir;

        let dir = temp_dir("seed-decision-production-no-worktree");
        let shared = idle_shared_with("seed-decision-production-no-worktree", |options| {
            options.timing.open_wait = Duration::from_millis(20);
        }).0;
        assert_eq!(seed_or_build(&shared, &dir, None, false), None);
        let queue = shared.lock().queue.state();
        assert!(queue.waiting.is_empty());
        assert!(queue.running.is_empty());
    }
}
