# Shared contract runners

The [interface conditions](../repo-api/CONDITIONS.md) define the assertions for each function.

- paths checks both fixtures: shared-git/tests/contract.rs::paths and repo-fake/tests/layout.rs::paths
- distance checks both fixtures: repo-state-git/tests/contract.rs::worktrees_and_distance and repo-fake/tests/layout.rs::worktrees_and_distance
- worktrees checks both fixtures: repo-state-git/tests/contract.rs::worktrees_and_distance and repo-fake/tests/layout.rs::worktrees_and_distance
- layout checks both fixtures: repo-state-worktrees/tests/contract.rs::layout and repo-fake/tests/layout.rs::layout
- index_changes checks both fixtures: repo-state-freshness/tests/contract.rs::index_changes and repo-fake/tests/layout.rs::index_changes
- initial_history checks both fixtures: vcs-history/tests/contract.rs::history and repo-fake/tests/history.rs::history
- history checks both fixtures: vcs-history/tests/contract.rs::history and repo-fake/tests/history.rs::history
- outside_history checks both fixtures: vcs-history/tests/contract.rs::history and repo-fake/tests/history.rs::history
- clean_tree checks both fixtures: vcs-worktree/tests/contract.rs::working_tree and repo-fake/tests/tree.rs::working_tree
- dirty_tree checks both fixtures: vcs-worktree/tests/contract.rs::working_tree and repo-fake/tests/tree.rs::working_tree
- sparse_tree checks both fixtures: vcs-worktree/tests/contract.rs::working_tree and repo-fake/tests/tree.rs::working_tree
- outside_tree checks both fixtures: vcs-worktree/tests/contract.rs::working_tree and repo-fake/tests/tree.rs::working_tree
- linked_tree checks both fixtures: vcs-worktree/tests/contract.rs::other_checkouts and repo-fake/tests/tree.rs::other_checkouts
- nested_tree checks both fixtures: vcs-worktree/tests/contract.rs::other_checkouts and repo-fake/tests/tree.rs::other_checkouts
