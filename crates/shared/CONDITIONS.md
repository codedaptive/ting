# Shared fixtures

Git discovery is no longer exported. The facade's own fixture functions are exercised by consumers.
The re-exported data and helpers keep their defining crates' tests.

- TempDir::new creates a fresh working directory for a fixture: ../shared-git/tests/contract.rs::paths
- TempDir::join resolves child names inside it: ../shared-git/tests/contract.rs::paths
- git runs fixture setup with local excludes: ../vcs-worktree/tests/contract.rs::working_tree
- init_repo commits the README and nested source: ../vcs-worktree/tests/contract.rs::working_tree
- add_worktree creates a linked checkout sharing the main store: ../shared-git/tests/contract.rs::paths
- dead_pid returns a reaped process id: ../builder-seed/tests/copy.rs::an_interrupted_build_is_discarded_only_before_the_schema_and_after_the_rebuild_ends
