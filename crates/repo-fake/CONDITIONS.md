# Supplied repository answers

- Supplied paths answers run the same checks as Git: tests/layout.rs::paths
- Supplied worktrees and distance answers run the same checks as Git: tests/layout.rs::worktrees_and_distance
- Supplied checkout relationships answers run the same checks as Git: tests/layout.rs::layout
- Supplied freshness answers run the same checks as Git: tests/layout.rs::index_changes
- Supplied history answers run the same checks as Git: tests/history.rs::history
- Supplied working tree answers run the same checks as Git: tests/tree.rs::working_tree
- Unspecified history reads → unavailable: tests/history.rs::unspecified_reads_are_unavailable
- Unspecified working tree reads → unavailable: tests/history.rs::unspecified_reads_are_unavailable
- Unspecified counts → unavailable: tests/history.rs::unspecified_reads_are_unavailable
- Linked and nested checkouts return the supplied metadata: tests/tree.rs::other_checkouts
