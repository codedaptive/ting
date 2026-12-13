# Shared fixtures

- TempDir::new creates a distinct directory for repeated names: tests/temp_dir.rs::child_borrows_a_path_and_drop_removes_the_owned_parent
- TempDir::join resolves the child inside its owner: tests/temp_dir.rs::child_borrows_a_path_and_drop_removes_the_owned_parent
- TempDir::subdir changes the borrowed path: tests/temp_dir.rs::child_borrows_a_path_and_drop_removes_the_owned_parent
- AsRef and Deref reach the child: tests/temp_dir.rs::child_borrows_a_path_and_drop_removes_the_owned_parent
- drop removes the parent and child but leaves a second owner alone: tests/temp_dir.rs::child_borrows_a_path_and_drop_removes_the_owned_parent
- git initializes the local excludes file: ../vcs-contract/tests/contract/main.rs::real_git
- git runs commands with a fixed fixture identity: ../vcs-contract/tests/contract/main.rs::real_git
- init_repo commits both fixture files: ../vcs-history/tests/git/history.rs::changed_between_names_an_add_a_change_and_a_delete
- git_out returns the trimmed object ID: ../vcs-history/tests/git/history.rs::changed_between_names_an_add_a_change_and_a_delete
- commit_all stages edits and returns the new commit: ../vcs-history/tests/git/history.rs::changed_between_names_an_add_a_change_and_a_delete
- add_worktree creates a linked checkout sharing the main store: ../shared-git/tests/roots.rs::a_linked_worktree_has_its_own_root_and_shares_the_repository_store
- dead_pid returns a reaped process id: ../builder-seed/tests/copy.rs::an_interrupted_build_is_discarded_only_before_the_schema_and_after_the_rebuild_ends
